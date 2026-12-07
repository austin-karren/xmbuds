# 0006: First-run LE Audio setup by the app; app-driven connection mode switcher

Status: proposed, 2026-12-04 (owner direction in chat; awaiting owner read of this ADR).

*Section 3 amended by ADR-0007: the daemon still never pairs, but the frontend now
pairs on the user's press, and the first switch to LE hands off to onboarding.*

## Context

ADR-0002 carries dictation on LE Audio, and it said the system changes LE
Audio needs (BlueZ `Experimental`) were the owner's, made by hand. The owner
has ruled the other way (2026-12-04):

> You can edit the bluetooth/main.conf but I'd like the app to do that on first
> install (first as a check to see if the users device supports LE audio, then
> it will disable the option in the app if their desktop hardware doesn't
> support it, so it should be a startup script in the app.) If the user needs
> to touch their linux config or interact with a CLI to make this app work then
> we've failed.

> You need the app to turn on support for LE first then use the app to switch
> the buds to LE mode. Not the other way around ... The buds may disconnect and
> attempt to reconnect when switching between standard and LE mode. You may have
> to take that into account when designing the app mode switcher.

And, as a later correction (2026-12-04): "The app enables LE support first, then
the USER switches the buds to LE mode using the app. The app never switches the
mode on its own (that would introduce weird behaviors). On first load the buds
will likely be in standard (Classic) mode. LE is the best experience, but the
app must not enforce LE."

What is true on this machine today (read-only, 2026-12-04; `docs/plans/le-audio-test.md`):
BlueZ 5.87, `btmgmt info` lists `cis-central cis-peripheral` as current
settings, `/etc/bluetooth/main.conf` has `Experimental` and
`KernelExperimental` commented out, `/etc/bluetooth` has no drop-in directory,
polkit is running, and the owner's WirePlumber file whitelists `bluez5.codecs`
without `lc3`.

### What Pods does

Pods never edits system config. Its only root code is packaging: a pacman hook
(`packaging/omarchy/pods/90-pods-user-setup.hook` and `package-user-setup` at
661ebdd) that restarts the user daemon and starts a per-user setup unit
(`pods-setup.service`, `graphical-session.target.wants`); `packaging/install.sh`
uses `sudo` once, only for dependency packages. Its user unit is hardened
(`NoNewPrivileges=yes`, `ProtectSystem=strict`). Pods needs no BlueZ change.
We copy its shape (the Omarchy/Arch package as the main install route, a
per-user setup unit at session start, a hardened daemon, root only at package
time) and differ in that we need one root-owned edit after install.

Owner rule (2026-12-04): **the final app works without sudo and without a
terminal.** The user never types a password into a CLI, and the design does
not assume one. In the owner's words:

> If the app needs a prompt when launched to change something that is fine but
> I don't want to touch a tui or sudo prompt ever when using this app. I know
> apps can modify system things if setup properly so figure it out.

**The rule:** an in-app (GUI) prompt or confirmation, including at launch, is
fine. A terminal, a TUI, `sudo`, or a password typed into a CLI is never
acceptable. The design below meets it with an `allow_active=yes` polkit action
and the in-app card as consent. A graphical polkit authentication dialog is
acceptable only as a fallback, never a terminal.

## Decision

### 1. How the BlueZ change is made

#### Options considered

BlueZ LE Audio needs two things at `bluetoothd` start, and both are needed
(BlueZ 5.87 source, tag `5.87`):

- **`Experimental = true`** (D-Bus experimental interfaces). `bap_profile` in
  `profiles/audio/bap.c` is declared `.experimental = true`, and
  `src/profile.c` refuses to probe an experimental profile unless
  `G_DBUS_FLAG_ENABLE_EXPERIMENTAL` is set ("D-Bus experimental not enabled").
  Without it there is no BAP at all, whatever the kernel allows.
- **`KernelExperimental` containing the ISO socket UUID**
  `6fbaf188-05e0-496a-9885-d6ddfdb4e03e`. `bap.c` also checks
  `btd_kernel_experimental_enabled(ISO_SOCKET_UUID)` and the adapter's
  `EXP_FEAT_ISO_SOCKET` before it sets up streams.

So `KernelExperimental` alone is not enough, and `Experimental = true` stays.

**Trade-off, stated plainly.** `Experimental = true` is wider than "LE Audio".
It is a single switch that turns on **every** BlueZ D-Bus interface, method and
property BlueZ marks experimental (for example BAP's `SetConfiguration`,
`Reconfigure`, other experimental profiles such as broadcast audio, and
experimental adapter and device properties), for every client on the system
bus. BlueZ has no finer switch. We accept it because LE Audio cannot work
without it, the interfaces are still subject to BlueZ's own D-Bus policy (the
same callers that can drive BlueZ today), and `undo` turns it back off. The
kernel side stays narrow: only the ISO UUID is added, never `true`.

1. **The package install does the enable** (a pacman hook, like Pods'
   `90-pods-user-setup.hook`; install already runs as root). Rejected as the
   enabler. It edits the system before the capability check can say whether
   the hardware supports LE Audio, with no in-app consent and no visible
   result; it would restart Bluetooth (dropping every device, ending a call)
   in the middle of `pacman -Syu`; and the undo would have to be a package
   action. The package **is** kept as the route that installs the helper and
   policy below, the one time root runs, as with any app.
2. **A packaged polkit action for a small helper, `allow_active=yes`.**
   Chosen. The active desktop user runs it from the app with no password and
   no terminal, after the check passes and after pressing the in-app button.
3. **A BlueZ mechanism that avoids editing `main.conf`.** Checked on this
   machine (BlueZ 5.87-2, read-only):
   - *A conf drop-in:* none. `bluetoothd` reads only
     `$CONFIGURATION_DIRECTORY/main.conf` (`/etc/bluetooth/main.conf`); its
     strings have no `conf.d`, and `/etc/bluetooth` has no drop-in directory.
   - *A D-Bus switch:* none for `Experimental`. It is read once at start
     (`main.conf` or the `-E` flag); no `org.bluez` method changes it at
     runtime, and the adapter exposes no `ExperimentalFeatures` until it is on.
   - *The kernel half at runtime:* the mgmt "Set Experimental Feature" command
     (`btmgmt exp-iso`) toggles ISO sockets, but needs `CAP_NET_ADMIN`, does
     not survive a reboot or adapter reset, and does nothing for the D-Bus half.
   - *A systemd drop-in for `bluetooth.service`* adding `-E -K <uuid>` to
     `ExecStart`: avoids `main.conf` but is still a root write under `/etc`, has
     to copy the distribution's `ExecStart` line (and silently breaks when Arch
     changes it), and hides the setting from where BlueZ documents it. Rejected.
   So no supported mechanism avoids a root-owned, start-time setting; `main.conf`
   is the documented one and the owner allowed it.

#### The helper and its polkit action

- A helper, `xmbuds-le-setup`, installed root-owned under `/usr/lib/xmbuds/` by
  the package, with a polkit policy under `/usr/share/polkit-1/actions/`. Two
  actions, **apply** and **undo** (ids provisional:
  `io.xmbuds.le-audio-setup.apply`, `.undo`), each with
  `allow_active=yes`, `allow_inactive=no`, `allow_any=no`: only a user in the
  active local desktop session may run it, with no password prompt. SSH,
  inactive (switched-away) sessions and other seats are refused.
- **Why no password is acceptable.** The helper is narrow enough that what it
  can do is what the user already consented to in the app:
  - it takes **only a verb** (`apply`, `undo`); never a path, value or UUID.
    The file, the two keys and their values are constants in the binary.
    Tests drive the same logic as a library function with a temp path; the
    installed binary has no path override;
  - `apply` re-runs the capability check itself and refuses if it fails;
  - it backs up, writes atomically, reads back, and rolls back on any mismatch;
  - `undo` restores the two keys' recorded prior values.
  **What an attacker holding the active session can do with it:** restart
  `bluetooth.service` (drop every Bluetooth link for a few seconds) and set or
  restore two keys in `[General]` to fixed values, which turns BlueZ's
  experimental D-Bus interfaces on or off (the trade-off above). Nothing else:
  no other file, no other key, no arbitrary value, no code run as root. The
  in-call guard below also stops it from cutting a call. Restarting
  Bluetooth repeatedly is a nuisance the same session can already cause by
  switching Bluetooth off in the stock panel. That is the accepted risk.
- **Consent is the in-app button**, not a password. The app calls the helper
  only after the user presses "Turn on LE Audio support" (or "Undo") on a card
  that says what happens (section 2).
- `apply` does, in order: (a) refuse unless the capability check (below) passes,
  re-run by the helper itself, not trusted from the caller; (b) copy
  `main.conf` to `/var/lib/xmbuds/main.conf.<UTC timestamp>.bak` and record the
  two keys' prior values (or "absent") in `/var/lib/xmbuds/le-setup.json`;
  (c) set exactly two keys in `[General]` and touch nothing else:
  `Experimental = true`, and the ISO-socket UUID in `KernelExperimental`
  (never `true`, so no other kernel experiment is switched on). The edit is a
  line-level edit, not a rewrite: every comment, blank line, other key and
  other section is kept byte for byte, and the stock commented-out
  `#Experimental = false` line is left in place with the active key added
  under `[General]`. Merging `KernelExperimental`: if absent or `false`/`off`,
  it becomes the ISO UUID; if it is a UUID list, the ISO UUID is appended
  (case-insensitive, no duplicate) and the others are kept in order; if it is
  `true`/`on` (all experiments, already a superset), it is left as is. `undo`
  restores the exact prior line (or removes the key if it was absent); (d) write atomically (temp file, `fsync`, rename), keeping mode and
  owner; (e) re-read and parse the file and require both values; on a mismatch
  restore the backup and fail; (f) restart `bluetooth.service`; (g) read back
  from BlueZ: the adapter's UUID list shows the LE Audio services (PACS
  `0x1850`, ASCS `0x184E`). If (g) fails the helper restores the prior values,
  restarts again and fails. `undo` restores the recorded prior values (only
  those two keys, so a later hand edit elsewhere survives), restarts, and reads
  back the same way. The restart is the helper's last mutating step both ways.
- **In-call guard, in the helper.** `apply` and `undo` both refuse, before any
  write, while any call or capture audio is live on any Bluetooth device,
  because the restart drops every link. The helper checks what root can see
  without the user's PipeWire session: the kernel's HCI connection list
  (`HCIGETCONNLIST`) for any SCO/eSCO link (HFP call or mic audio), and BlueZ's
  `org.bluez.MediaTransport1` objects for any LE Audio source (mic) transport in
  state `active`. The app checks the same before it enables the button; the
  helper's check is the one that counts, because the app's view can be stale.
  A refusal is `Failed(InCall)` with "Finish the call first".
- The app **never** writes `main.conf` from any other code path, and the helper
  never touches WirePlumber, PipeWire or any other file.
- *A D-Bus-activated system service* instead of a `pkexec` helper: rejected for
  now, as more moving parts than a two-verb helper. Revisit if the helper grows.

#### Install routes

The Omarchy/Arch package is the main and only user route: it installs the
helper, the policy, the units and the panel, and is the one time root runs, as
with any app (Pods' route, `packaging/omarchy/pods/` at 661ebdd). If an
`install.sh` is kept, it is a **developer route** only and is not something a
user is asked to run.

### 2. Startup check and first-run flow

A per-user setup unit (`xmbuds-setup.service`, wanted by
`graphical-session.target`, like `pods-setup.service`) runs the **capability
check** at each login until a final state is reached. The check is read-only
and unprivileged, and `xmbudsd` runs the same code to keep the result fresh.
It reads:

1. the controller: the kernel management interface's `READ_INFO` supported and
   current settings include `cis-central` (as `btmgmt info` does) (hardware
   and kernel);
2. BlueZ: version new enough for LE Audio and the `org.bluez` adapter present;
3. PipeWire: the BlueZ plugin has an LC3 codec (the module file and the
   `liblc3` library are present).

Result: `supported`, `unsupported(reason)` or `unknown(reason)`. Only an
explicit `supported` enables the option. `unsupported` and `unknown` both
**disable the LE Audio option in the UI and show the reason** (`unknown` also
shows Retry). The app never says "edit your config".

Setup state is a pure machine in `crates/core` and a field in `status.json`:

```
NotChecked -> Checking -> Unsupported(reason)          final until a re-check
                       -> Unknown(reason)              re-check on Retry / next login
                       -> AlreadyEnabled               config and BlueZ already show LE Audio; no prompt
                       -> Offered                      user-visible card, never a modal on login
Offered -> Applying (user pressed "Turn on LE Audio support"; no password)
        -> Declined (not now; re-offered only from settings)
Applying -> Verifying -> Enabled
                      -> Failed(reason, rolled back)   includes "not the active session"
Enabled -> Reverting (user pressed Undo in settings) -> Off / Failed
```

The card says what will happen before anything runs: the app will change
Bluetooth's configuration, Bluetooth restarts, **every Bluetooth device
disconnects for a few seconds** (a call on the buds ends), and it can be
undone from settings. The user presses to go on. The app does not restart
Bluetooth while it can see the buds in a call (an active HFP or capture
stream); it holds the card disabled with that reason.

`xmbudsd` is sandboxed with `NoNewPrivileges=yes` (as Pods' unit is), which
stops `pkexec` from working inside it. So the daemon only reports state; the
privileged step runs from the frontend's own process (`xmbuds setup apply|undo`,
spawned by the panel button, which calls `pkexec` on the helper; the user never
types it). Because the action is `allow_active=yes`, no authentication agent or
password is needed. If a distribution or admin override makes polkit ask
for authentication anyway, the desktop's graphical polkit dialog is the
fallback; the app never falls back to a terminal. If polkit refuses (not the
active session, or no graphical agent), the state is `Failed` with that reason
and no CLI instructions.

**`xmbudsd` survives the restart.** During `apply` and `undo`, `org.bluez`
leaves the system bus and comes back. The daemon treats that as a normal
event, not a crash: it watches `NameOwnerChanged` for `org.bluez`, marks the
buds disconnected and the setup state `Verifying`, drops its control link
without retrying, and when `org.bluez` returns it re-reads the adapter and
devices and reopens the control link once the buds reconnect by themselves
(ADR-0005). It does not exit, and systemd does not restart it. A test with
`xmbuds-fake` drives this: BlueZ vanishes, returns, and the status recovers.

The WirePlumber `lc3` whitelist on this machine is **not** the app's to change
(AGENTS.md). When PipeWire's active codec list excludes `lc3`, the check
reports `unknown("PipeWire not offering LC3")` and says so. It is a property of
this machine, which is meant to drift back to stock Omarchy, not an app feature.

### 3. Connection mode switcher

First-run setup enables LE **support** only. It does not switch the buds. On
first load the buds are likely on Classic, and that is a fully supported mode:
every feature in ADR-0003 works on Classic, and the app never enforces LE Audio.
LE Audio is the best experience, so once support is on and the buds are on
Classic the app makes **one clear suggestion** (a dismissible line next to the
mode control, not a modal). Dismissing it is remembered; it does not come back
on reconnect, at login or on a timer. The switch itself is always the user
pressing the control.

The user switches Classic ↔ LE Audio from the app (an MDR connection-mode write
with read-back). The app never switches by itself, at startup, on reconnect or
as a side effect of anything.

- **Order.** Host first, then buds. The switch to LE Audio is enabled only
  when setup is `Enabled` or `AlreadyEnabled`; otherwise it is disabled with
  "Turn on LE Audio support first". Switching back to Classic needs no setup.
  Undoing setup while the buds are on LE Audio first asks the user to switch
  the buds to Classic.
- **Confirm first.** The press opens a confirmation naming the drop: audio and
  any call on the buds cut for a few seconds while the buds reconnect.
- **The drop is expected.** The switcher is a pure machine in `crates/core`
  (`xmbuds-core`), driven by events from `xmbudsd`:

```
Idle(mode)
  -> Pending(target, deadline)            user confirmed; write sent
Pending -> LinkDropped                    expected; not an error
        -> ReadBack                       write acknowledged and no drop within
                                          the drop window; read the mode now
        -> ReadBack                       deadline passed with no drop and no
                                          acknowledgement; read once, which
                                          ends in Done or a Failed below
LinkDropped -> Reconnecting               BlueZ shows the buds again
            -> Failed(NoReconnect)        deadline passed, buds did not come back
Reconnecting -> ReadBack                  control link reopened once, no retry loop
Reconnecting -> LinkDropped               a second drop: go back and wait again,
ReadBack     -> LinkDropped                 under the same deadline (not reset)
ReadBack -> Done(target)                  a re-read shows the target mode
         -> Failed(NotApplied)            buds are up and still on the old mode
         -> Failed(Unverified)            buds are up, mode cannot be read
```

- **A second drop.** The buds may drop more than once while they move between
  Classic and LE Audio (for example the Classic link goes, then the LE link
  comes up and settles). A drop in `Reconnecting` or `ReadBack` returns to
  `LinkDropped` and waits again; the overall deadline set at `Pending` is not
  reset, so repeated drops still end in `Failed(NoReconnect)` and never loop
  forever. A read in flight when the link drops is discarded, not counted.
- **Read-back (AGENTS.md).** `Done` requires a re-read. Preferred: MDR on the
  reopened control channel. If the XM6 moves control off RFCOMM in LE Audio
  (PLAN open question 2), the read-back is what BlueZ and PipeWire show for the
  device (an LE Audio transport, an LC3 codec for LE, or the Classic profile
  for Classic). If neither confirms, the result is `Failed(Unverified)`, never
  `Done`.
- **Settle hold.** While `Pending`, incoming reads cannot overwrite the pending
  field (PLAN: optimistic UI with a settle hold), and the panel shows
  "Switching… the buds may disconnect".
- **No tight loops, no connection control (daemon).** *Superseded in part by
  ADR-0007: pairing is the frontend's, on the user's press.* The daemon obeys ADR-0005: it
  waits for BlueZ to report the buds, opens the control link once per
  reconnect, and does not call `Connect`, `Pair`, `Remove` or `SetCardProfile`.
  If the buds do not reconnect by themselves, the message is "The buds
  didn't reconnect. Reconnect them from the Bluetooth menu", with no repair
  attempt. The stock `omarchy.bluetooth` panel owns connecting.
- **Messages are specific** per failure above, and the machine ends in `Failed`
  with the previous mode shown, never stuck in `Pending`.
- **Timeouts.** One deadline from the write to `Done`, plus a shorter one inside
  it for the reconnect. The values come from the measured drop and reconnect
  times, not a guess. TODO: cite `knowledge/xm6-le-audio.md` (d-probe's LE Audio
  test) when it lands; until then the build issue sets conservative constants
  and names them as provisional.
- If the XM6 does not accept the write (PLAN open question 5, answered only by
  the m3 write on the owner's go), the control becomes instructions for Sony's
  app, as ADR-0003 already allowed, and first-run setup still stands.

### 4. Hardware and testing

Building and testing this touch the owner's primary call device. Everything
runs against `xmbuds-fake` and a temp `main.conf`. The first real `apply` (it
restarts Bluetooth and drops every link) and the first real switch run only on
the owner's explicit go, reversible, with before and after reads
(AGENTS.md). The hand-run steps in `docs/plans/le-audio-test.md` stay valid and
need not use the helper.

## Consequences

- This reverses ADR-0002's "the owner's change, written as an ADR": the app now
  edits `main.conf`, through this one path only. AGENTS.md, ADR-0002, ADR-0003
  and `docs/PLAN.md` are amended in the same change.
- It still never writes WirePlumber or PipeWire config, never edits anything
  else under `/etc/bluetooth`, and never calls `SetCardProfile`.
- Restarting `bluetooth.service` disconnects every Bluetooth device, so apply is
  user-pressed and warned, never silent. One restart on first setup is the cost
  of editing `main.conf` at all (BlueZ reads it at start).
- A new root-owned artifact (helper plus `allow_active=yes` policy) enters
  packaging; it is the security surface of this feature and is reviewed as
  such. The user never needs `sudo`, a password or a terminal.
- The state of setup and of the switcher is in `status.json`; frontends render
  it and need no logic.
- If `/etc/bluetooth/main.conf` is missing or unparsable, `apply` fails closed
  without writing.

## Follow-up issues (after acceptance)

Setup check and state machine (core); `xmbuds-le-setup` helper, polkit policy and
packaging; `xmbuds-setup.service`; switcher machine and daemon wiring; panel
card and switch UI. Each is its own issue under milestone m3.
