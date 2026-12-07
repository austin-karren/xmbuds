# 0007: App-driven LE pairing and onboarding

Status: proposed, 2026-12-07 (owner direction in the d-review lane; awaiting owner read of this ADR).

Amends ADR-0006 section 3 and the "connecting is the stock menu's" lines of
ADR-0005/0006; see "What this supersedes".

## Context

With LE Audio on, the stock Omarchy Bluetooth menu cannot pair the XM6. In
pairing mode the buds advertise two identities with one name, `WF-1000XM6`: a
Classic one (public `58:18:…`) and an LE one (random `CA:72:…`)
(`knowledge/xm6-le-pairing-onboarding.md` in d-probe's worktree
`~/workspaces/xmbuds.3-le-audio-test-plan`, **not merged yet**; cited by
path). The menu lists them side by side; picking the Classic one ends in an
HFP `Connection refused`. The owner also saw that in LE mode each bud may
advertise on its own random address, and one test bonded a single bud
(`CA:72:3B:9E:3E:FA`, rank 1 of a Size-2 set) while BlueZ never added the
second. Pairing the LE identity by address with a `NoInputNoOutput` agent,
then `trust` and `connect`, worked with no prompt, and WirePlumber then chose
`bap-duplex` with LC3.

The owner's requirements, in his words: the app owns Linux LE compatibility and
pairing; onboarding is GUI pop-ups, no terminal; when onboarding is complete the
top-bar app has all basic features; if the buds are reset or unpaired, the app
goes back into onboarding (section 5: when no XM6 bond remains). His rules for this spec:

1. LE pairing is only needed for LE. Classic works with no onboarding, and all
   of ADR-0003 works on Classic.
2. Without LE (host support off, or the buds not paired for LE) the app still
   works and the LE option is greyed out. Pressing the greyed option starts LE
   onboarding: the first-run host setup if needed (ADR-0006 section 2), then
   pairing.
3. The app opens from the desktop's app menu (Omarchy, KDE Plasma and GNOME; widened to
   every desktop, section 6),
   because with no paired buds there is no bar or tray entry to start from
   (Omarchy's icon hides: `Panel.qml:23`, `hideWhenDisconnected`).

Pods leaves pairing to `omarchy.bluetooth` (`knowledge/plugin-design-decisions.md`
@661ebdd). That works for AirPods; it does not for two same-named LE identities.
We differ, and `docs/PLAN.md` records it.

## Decision

### 1. LE is optional; Classic needs no onboarding

The app is fully usable with no LE bond and no host setup. The connection-mode
area shows an **LE Audio** option; when LE is not ready (host support off per
ADR-0006, or no LE bond for the buds) it is **greyed with the reason**. Pressing
it opens onboarding. Nothing else is gated on it, and the app never opens
onboarding by itself on a Classic-only user, at login or on a timer. (The one
suggestion ADR-0006 allows stays: dismissible, remembered, never a modal.)

### 2. Onboarding is a user-pressed flow of four steps

```
Start(from the greyed LE option, or "Set up LE Audio" in the panel)
 1 HostSetup     ADR-0006 section 2, skipped when AlreadyEnabled/Enabled
 2 BudsLE        guided: LE is turned on in the buds, off this host
 3 Pair          discover, pair, trust and connect (section 3)
 4 Verify        read back (section 3); only then Done
Failed(step, reason) -> Retry that step, or Cancel; never silent, never stuck
```

It is a pure machine in `crates/core`, a field in `status.json`
(frontends render it, no logic), and each step names itself on failure.

**Step 2 is guided, not automatic.** Turning LE on is a setting held by the
buds, and on the XM6 the first time needs the phone: Sound Connect's LE button,
re-pair on the phone, then Android's device-details LE toggle (what the owner
did before the probe run). The app shows those steps as a pop-up checklist
("Use the Sound Connect app to enable LE Audio, then press Continue"). The app
does not try an MDR connection-mode write to skip this until PLAN question 5
has an answer from an owner-approved write (ADR-0003). If it does later turn out
to work, that is a change to this ADR.

### 3. Pairing: what the app does, on the user's press

Pairing runs only on the user pressing a button in onboarding, after a card
saying what will happen (the buds' current link drops; put the buds in pairing
mode in the case; the window is about 5½ minutes, so the card shows a timer).

- **Who calls BlueZ.** The privilege is not the question (the BlueZ D-Bus
  policy, `/usr/share/dbus-1/system.d/bluetooth.conf`, lets any user talk to
  `org.bluez`; no root, no polkit). The daemon is. `xmbudsd` keeps ADR-0005's
  and ADR-0006's rule: it never calls `Connect`, `Pair`, `Remove` or
  `SetCardProfile`; it only observes BlueZ and reports. Pairing runs in the
  frontend's own process, `xmbuds pair|forget` spawned by the panel button
  (as `xmbuds setup` is, ADR-0006), against `org.bluez`, and prints progress the panel
  shows. The user never types it.
- **Discover.** Start discovery for LE and BR/EDR only for the duration of the
  flow and stop it after. **Before pairing**, a device is a candidate XM6 when
  it advertises the Sony vendor UUID `1f60b5fa-…` **and** ASCS `184e`, with the
  name `WF-1000XM6`; never by name alone (the name is shared by both identities
  and by other Sony models). Modalias is not used here: an unpaired LE identity
  shows none on this host, because BlueZ reads it from the DIS PnP ID after a
  GATT connect (d-review's scan of 2026-12-07; journal `read_pnpid_cb() Error
  reading PNP_ID`). **After pairing**, the app confirms Modalias
  `usb:v054Cp0F86…`; on a mismatch it removes the bond it just made and fails
  the step with "Not a WF-1000XM6".
- **One entry.** The list shows one "WF-1000XM6" for both buds. The Classic
  identity is not offered to pair (below). LE entries are merged into one by
  the Coordinated Set membership BlueZ reports once one bud is bonded
  (`org.bluez.DeviceSet1`, `Size`, `Rank`); before that, by the advertised
  UUIDs above and being seen in the same pairing window. TODO: how many LE
  identities one case advertises (one device, or one per bud) was not settled
  by the probe (`knowledge/xm6-le-pairing-onboarding.md` saw one; the owner's
  test saw one bud bonded of a Size-2 set; out of pairing mode d-review saw two
  random-address advertisers with ASCS, either per-bud identities or rotating
  private addresses). The build issue's first act is a read-only scan on the
  owner's go, and this section is amended with the answer.
- **Pair.** Register the app's own agent with capability `NoInputNoOutput`
  for the flow only and unregister it after. It does not call
  `RequestDefaultAgent`, so Omarchy's default agent is not displaced; `Pair()`
  uses the calling process's agent. `NoInputNoOutput` means Just Works pairing,
  with no MITM protection; that is what the buds offer and is accepted for
  earbuds. Pair the first LE identity, then
  `trust`, then `connect`. The probe saw the link drop right after pairing and
  `connect` take 19 s: the step waits and retries within the window, it does not
  loop forever.
- **The second bud.** When a second LE identity of the same set is seen, pair,
  trust and connect it too. The app does not count on BlueZ adding it. If none
  is seen, the flow goes on with one (see Verify).
- **Classic identity.** The app pairs only the LE identity. LE alone gave
  playback and the mic (`bap-duplex`), and the Classic identity left unpaired
  has no HFP to refuse. If a Classic bond or a stale entry of the buds is
  present, onboarding offers to remove it as part of its own press (it is the
  "stale entries" the owner named), and says so first. TODO: whether the daemon
  can reach MDR with only LE bonded is PLAN question 2 and the probe's
  open point. If it cannot, a Classic bond is needed beside the LE one and this
  section changes; the ADR does not guess.
- **Pairing window, phone and stale entries.** The card counts down the window
  from the first sighting. If the window ends first, the step fails with "Put the
  buds back in pairing mode" and a retry. If the buds connect to the phone
  instead (phone Bluetooth holding them), the app cannot see them in pairing
  mode and says "Turn off Bluetooth on the phone, or forget the buds there,
  then retry". Entries BlueZ holds for the buds that are not paired are removed
  at the start of the flow, nothing else is.
- **Verify, read back (AGENTS.md).** Done only when a re-read shows: every bud
  paired LE identity `Paired`, `Bonded` and `Connected`, with at least one;
  PipeWire shows a `bluez_card` with a `bap-*` profile whose codec is LC3.
  One LE identity with that card is Done (the probe's working run had exactly
  that). When a second set member was seen, it must also be paired and
  connected; when `DeviceSet1` reports a `Size` larger than the members bonded,
  Done is shown with a note, not a failure. TODO: whether a complete set is
  required is tied to the identity-count TODO above and is settled with it.
  Otherwise `Failed(step)` naming the step that did not show up (not paired,
  not connected, no card, not LC3), with Retry. The
  app never forces the PipeWire profile; whichever BAP profile WirePlumber picks
  counts (`bap-duplex` in the probe).

### 4. Forget

"Forget" (settings, confirmed) removes every bond of the buds (each LE
identity, and the Classic one if present) with `RemoveDevice`, and reads back
that none remains in BlueZ. It touches only devices matched as in section 3.
It is how the owner resets to zero to test onboarding. It is reversible by
pairing again; the buds' side may need its own reset.

### 5. Re-entry

Onboarding is *needed* only under one rule, the same one section 6 uses for
the bar: **BlueZ holds no bonded XM6 device, in either mode** (a device matched
as in section 3, Classic or LE). It is a live read of BlueZ, not a stored flag,
so a reset done outside the app (`bluetoothctl remove`, the Omarchy menu) brings
onboarding back, and a bond that existed before install counts as a record.
That is the case the owner's "reset or unpaired" means: it holds only when no
record remains.

- A connect failure while a bond exists never raises onboarding or a card. It
  goes to status and its message (ADR-0005/0006 wording).
- Losing the LE bond while a Classic bond remains only greys the LE option with
  its reason; no card. A Classic-only user who forgets the buds gets no LE card
  (rule 1); with no bond left, the rule above applies.
- When onboarding is needed the panel offers the flow (a card, never a modal,
  never automatic pairing). Not yet tested: a reset on the buds' side, forgetting
  on the buds' side (`knowledge/xm6-le-pairing-onboarding.md`).

### 6. How the app opens: an app-menu entry and one setup window

Owner rule (addendum, 2026-12-07): the app opens from the desktop's **app menu
on every desktop** (Omarchy, KDE Plasma, GNOME and the SNI tray; the owner
widened it from three to all, see below). With no paired buds there is no bar
or tray entry (Omarchy's icon hides: `Panel.qml:23`, `hideWhenDisconnected`),
and a user can quit or close a tray item, so the menu entry is the always
available way back in.

- **One `.desktop` entry**, installed by the package, listed in each
  desktop's launcher. It must work with no buds paired and the daemon
  reporting disconnected; it starts `xmbudsd` if needed (ADR-0004), shows the
  setup window and **relaunches the app into its home**: the top bar on Omarchy,
  the tray on KDE, GNOME and the SNI tray. Only the default home differs per
  desktop; the entry is the same everywhere.
  - **"Tray" means each desktop's own frontend** (ADR-0003/PLAN): the Plasma
    widget on KDE, the GNOME Shell extension's indicator on GNOME, the SNI tray
    app elsewhere. Stock GNOME shows no SNI tray without the AppIndicator
    extension, so GNOME's home is its own extension, not the SNI app.
  - **On Omarchy, "relaunch" means** making sure `omarchy-shell` has the
    plugin loaded, and the bar icon overriding `hideWhenDisconnected` when no
    XM6 bond exists so it can show onboarding. The build issue states both.
- **One standalone setup window, shared by all desktops** (decided here). A
  GNOME quick-settings item and a Plasma applet cannot be opened from a launcher
  the way Omarchy's IPC (`omarchy-shell xmbuds open`, target `xmbuds`, method
  `open()`, verified) can, and Omarchy's panel is anchored to a button that may
  be hidden. So the entry launches the window, not a panel. The window holds
  onboarding (sections 1 to 5), Forget, and the status view; it renders
  `status.json` like every frontend and has no logic of its own. Each
  desktop's panel links to it ("Set up LE Audio") instead of hosting the
  pairing UI, so the flow exists once.
- **Toolkit and packaging of the window** are not decided here. TODO: pick when
  the build issue is written, so GNOME, KDE, the tray and Omarchy can all run it
  (ADR-0004's one daemon, thin frontends).
- **Owner answer, app-menu entry on every desktop (2026-12-07, ~17:00,
  supersedes the earlier answer that the tray needs none):** the SNI tray gets
  the entry too. Reason: a user can quit or close the tray item, and the entry
  brings it back by relaunching it into the tray. Default home: Omarchy = top
  bar; other desktops (KDE, GNOME, SNI tray) = the tray.
- **Owner answer, Omarchy bar icon (2026-12-07):** user intent cannot be
  determined deterministically, so:
  - the app is always openable from the app-menu entry; that is the onboarding
    path;
  - the bar icon shows the onboarding entry **only when BlueZ holds no bonded
    XM6 device, in either mode** (Classic or LE; matched as in section 3). It is
    a live test, with no sticky "ever connected" flag, so the owner's resets
    outside the app bring it back, and a bond from before install counts (this
    settles the earlier TODO);
  - when a bond exists, the bar icon does not show onboarding. LE onboarding is
    then reached from the app (the greyed LE option) or the app-menu entry.
- Whether Omarchy's panel opens while its icon is hidden is not needed for the
  window. The `omarchy-shell xmbuds open` call stays for the panel itself, and
  the Omarchy desktop entry does not depend on it.

### 7. The mode switcher hands off to pairing

ADR-0006 section 3 assumed the buds reconnect by themselves after a mode
switch. On the XM6 the first switch to LE needs a new LE bond on each host. So:

- When the host has no LE bond for the buds, the LE option is greyed (section 1)
  and the switcher is not offered; the user is in onboarding, not the switcher.
- When the buds were switched to LE (in the app after pairing, or by Sound Connect)
  and do not come back, `Failed(NoReconnect)` is no longer worded "reconnect
  from the Bluetooth menu" **when no LE bond exists**: it goes to onboarding
  step 3. With a bond it keeps ADR-0006's wording.
- The switch back to Classic needs no onboarding, but the Classic identity
  may need its own bond. TODO: not tested (probe "Not tested yet": Classic-only
  pair, both identities paired).

### 8. Hardware and testing

The pair and forget steps touch the owner's primary call device. All code runs
against `xmbuds-fake`, which gains a pairing simulation (two identities,
a set, a window timer, the failures above). A real run happens only on the
owner's explicit go, with a read of BlueZ and PipeWire before and after, and
only reversible steps (AGENTS.md). Pair and forget never run from a test or
from CI.

## What this supersedes

- ADR-0006 section 3, the bullet "No tight loops, no connection control": the
  **daemon** still never calls `Connect`, `Pair`, `Remove` or `SetCardProfile`;
  the **frontend, on the user's press**, now does pair, trust, connect and
  remove for the XM6 only. "The stock `omarchy.bluetooth` panel owns
  connecting" no longer holds for the first LE pairing. For everyday
  connecting after onboarding the stock menu still does.
- ADR-0006 section 3's no-reconnect message, as in section 7 above.
- ADR-0005's silence on pairing stands, since it is about the control link.
- ADR-0003 is unchanged: scope is the same four things.
- Still true: the app never writes WirePlumber or PipeWire config, and never
  calls `SetCardProfile` as a side effect.

## Consequences

- New user-pressed power over the owner's devices: pairing and removal of the
  XM6's bonds. It is why the flow is pressed, confirmed, matched by advertised UUIDs, confirmed by Modalias after pairing and
  verified by read-back, and why the daemon stays out of it.
- Pods difference: see `docs/PLAN.md`. Pods' pairing-free daemon stays the
  model for everything after onboarding.
- No root is involved. New: a `.desktop` entry and a standalone setup window
  (a new frontend surface shared by every desktop) in packaging.
- The probe's results are one device on one machine. The TODOs above are real
  gaps; they are not decided here.

## Follow-up issues (after acceptance)

Core onboarding machine and `status.json` field; `xmbuds pair|forget` against
BlueZ with the fake's pairing simulation; read-only scan to settle the
identity count (owner's go); panel onboarding card and greyed LE option; desktop
entry and the "no bonded XM6" bar-icon and re-entry rule (one live BlueZ test). Each is its own
issue under milestone m3.
