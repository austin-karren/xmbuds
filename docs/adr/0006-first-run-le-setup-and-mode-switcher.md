# 0006: First-run LE Audio setup by the app; app-driven connection mode switcher

Status: proposed, 2026-12-04 (owner direction in chat; awaiting owner read of this ADR).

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
We copy its shape (a per-user setup unit at session start, hardened daemon,
root only at package time) and differ in that we need one root-owned edit.

## Decision

### 1. One privileged path, narrow and auditable

- A packaged helper, `xmbuds-le-setup`, installed root-owned under
  `/usr/lib/xmbuds/`, and a polkit policy shipped with it. Two actions, **apply** and **undo**
  (ids provisional: `io.xmbuds.le-audio-setup.apply`, `.undo`), default
  `auth_admin`, no `allow_any`/`allow_inactive`. The user sees the desktop's
  own authentication prompt, once per action. No terminal.
- The helper is invoked by `pkexec` and takes **only a verb** (`apply`,
  `undo`). It never takes a path, a value or a UUID from the caller; the file,
  keys and values are constants in the helper. Tests drive the same logic as a
  library function with a temp path; the binary has no path override.
- `apply` does, in order: (a) refuse unless the capability check (below) passes,
  re-run by the helper itself, not trusted from the caller; (b) copy
  `main.conf` to `/var/lib/xmbuds/main.conf.<UTC timestamp>.bak` and record the
  two keys' prior values (or "absent") in `/var/lib/xmbuds/le-setup.json`;
  (c) set exactly two keys in `[General]` and touch nothing else:
  `Experimental = true` and `KernelExperimental = 6fbaf188-05e0-496a-9885-d6ddfdb4e03e`
  (the ISO-socket UUID, not `true`, so no other kernel experiment is switched
  on); (d) write atomically (temp file, `fsync`, rename), keeping mode and
  owner; (e) re-read and parse the file and require both values; on a mismatch
  restore the backup and fail; (f) restart `bluetooth.service`; (g) read back
  from BlueZ: the adapter's UUID list shows the LE Audio services (PACS
  `0x1850`, ASCS `0x184E`). If (g) fails the helper restores the prior values,
  restarts again and fails. `undo` restores the recorded prior values (only
  those two keys, so a later hand edit elsewhere survives), restarts, and reads
  back the same way. The restart is the helper's last mutating step both ways.
- The app **never** writes `main.conf` from any other code path, and the helper
  never touches WirePlumber, PipeWire or any other file.

Why a pkexec helper and not the alternatives:

- *A pacman hook that edits `main.conf` at install time* (Pods' root precedent):
  rejected. It edits the system with no prompt and no visible result, cannot
  show "unsupported" in the app, and does not cover `install.sh` installs.
- *A D-Bus-activated system service*: rejected for now, as more moving parts
  than a two-verb helper. Revisit if the helper grows.
- *Telling the user to edit the file*: rejected by the owner.
- *Not editing it* (ADR-0002's old position): rejected by the owner.

Both install routes ship the helper and policy: the Omarchy package installs
them as files; `install.sh` installs them with `sudo` once, the same way Pods'
`install.sh` already uses `sudo` for dependencies.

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
Offered -> Applying (user pressed "Turn on LE Audio support", polkit prompt)
        -> Declined (not now; re-offered only from settings)
Applying -> Verifying -> Enabled
                      -> Failed(reason, rolled back)   includes "authentication cancelled"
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
spawned by the panel button; the user never types it). If no
authentication agent is running the card says approval could not be asked, and
the state is `Failed`, with no CLI instructions.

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
        -> ReadBack                       link never dropped; read the mode now
LinkDropped -> Reconnecting               BlueZ shows the buds again
            -> Failed(NoReconnect)        deadline passed, buds did not come back
Reconnecting -> ReadBack                  control link reopened once, no retry loop
ReadBack -> Done(target)                  a re-read shows the target mode
         -> Failed(NotApplied)            buds are up and still on the old mode
         -> Failed(Unverified)            buds are up, mode cannot be read
```

- **Read-back (AGENTS.md).** `Done` requires a re-read. Preferred: MDR on the
  reopened control channel. If the XM6 moves control off RFCOMM in LE Audio
  (PLAN open question 2), the read-back is what BlueZ and PipeWire show for the
  device (an LE Audio transport, an LC3 codec for LE, or the Classic profile
  for Classic). If neither confirms, the result is `Failed(Unverified)`, never
  `Done`.
- **Settle hold.** While `Pending`, incoming reads cannot overwrite the pending
  field (PLAN: optimistic UI with a settle hold), and the panel shows
  "Switching… the buds may disconnect".
- **No tight loops, no connection control.** The daemon obeys ADR-0005: it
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
- A new root-owned artifact (helper plus policy) enters packaging; it is the
  security surface of this feature and is reviewed as such. `install.sh`
  installs need one `sudo`.
- The state of setup and of the switcher is in `status.json`; frontends render
  it and need no logic.
- If `/etc/bluetooth/main.conf` is missing or unparsable, `apply` fails closed
  without writing.

## Follow-up issues (after acceptance)

Setup check and state machine (core); `xmbuds-le-setup` helper, polkit policy and
packaging; `xmbuds-setup.service`; switcher machine and daemon wiring; panel
card and switch UI. Each is its own issue under milestone m3.
