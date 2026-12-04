# LE Audio test plan (for the owner's go; nothing here has been run)

**Status: plan only.** Issue #3. No step below was executed when this was
written. Every step marked **OWNER** changes the owner's system or the buds
and runs only on the owner's explicit go. Steps marked **READ** change
nothing.

It answers `docs/PLAN.md` questions 1 to 4:

1. Does the Intel AX210 set up LE Audio CIS with the XM6?
2. In LE Audio mode, does MDR over Classic RFCOMM still work?
3. Does multipoint survive LE Audio, and must the phone be on LE Audio too?
4. With both hosts on LE Audio, does the phone keep LE Audio?

It also measures what the owner's pain point 2 needs: does dictation work over
LE Audio without HFP, and how long does the mic take to start?

## What is already known (read-only, 2026-12-04)

- Adapter `hci0`: Intel AX210 (`usb:v8087p0032`), BlueZ 5.87, PipeWire 1.6.9.
  `btmgmt info` already lists `cis-central cis-peripheral` among **current**
  settings, so the kernel and controller advertise CIS.
- `/etc/bluetooth/main.conf` has `Experimental` and `KernelExperimental`
  both commented out. BlueZ's LE Audio (BAP) support is gated on them. The
  adapter has no `ExperimentalFeatures` value.
- `~/.config/wireplumber/wireplumber.conf.d/zz-shokupan-bluetooth-headset.conf`
  sets `bluez5.codecs` to a whitelist without `lc3`. BAP is blocked by that
  line until `lc3` is added (the file's own comment says so).
- The buds are on Classic, card profile `headset-head-unit` or A2DP AAC, and
  the connection mode reads "stable connection" over MDR
  (`knowledge/xm6-mdr-reads.md`).
- The MDR read tool is `xmbuds-probe`. It is read-only and opens and closes
  the channel on each run.

## System changes this test needs (owner decisions, not app code)

AGENTS.md: the app never writes BlueZ or WirePlumber config. These are the
owner's edits, by hand, and each has a reversal in "Undo" below.

| # | Change | File | Why |
|---|---|---|---|
| S1 | `Experimental = true` and `KernelExperimental = 6fbaf188-05e0-496a-9885-d6ddfdb4e03e` (ISO sockets) in `[General]` | `/etc/bluetooth/main.conf` | exposes BAP and ISO sockets in bluetoothd |
| S2 | add `lc3` to the `bluez5.codecs` array | `~/.config/wireplumber/wireplumber.conf.d/zz-shokupan-bluetooth-headset.conf` | lets PipeWire offer the BAP codec |

Restarting `bluetooth.service` (needed after S1) **drops every Bluetooth link
on this machine**, including the buds and any other device, and ends a call
in progress. Restarting WirePlumber (after S2) drops audio routing for a
moment. Do both when no call is open.

## Rules for the run

- Run it when the owner is not on a call and has time to repeat the setup.
  Allow 30 to 45 minutes.
- Stop at the first unexpected state and run the undo. Do not improvise a fix.
- Do not use `pactl set-card-profile`, `wpctl set-profile` or
  `bluetoothctl` profile switching to force a result. AGENTS.md bars
  `SetCardProfile` as a side effect. If WirePlumber does not pick a BAP
  profile by itself when something records, that is the finding. Whether to
  select one by hand is the owner's call at that point.
- Keep a log: `script -q -c bash /tmp/le-audio-test.log` for the shell, and
  paste outputs into `knowledge/xm6-le-audio.md` afterwards.
- Every OWNER step: run the "Before" read, do the step, run the "After" read,
  and compare. A step is done only when the "After" read shows the new value.

## Step 0. Record the starting state (READ)

Save all of this before anything changes. It is also the target of the undo.

```sh
D=58:18:62:xx:xx:xx   # the buds MAC, filled in by the owner
# The read-only probe, built from this repo (no root, reads only):
#   cargo build -p xmbuds-daemon --bin xmbuds-probe   (run in the repo checkout)
PROBE="/ABSOLUTE/PATH/TO/REPO/target/debug/xmbuds-probe"   # the owner sets this before running
mkdir -p ~/le-audio-test && cd ~/le-audio-test
bluetoothctl info $D                          > 0-bluetoothctl-info.txt
bluetoothctl devices Paired                   > 0-paired.txt
btmgmt info                                   > 0-btmgmt-info.txt
pactl list cards                              > 0-pactl-cards.txt
pw-dump                                       > 0-pw-dump.json
grep -vE '^\s*(#|$)' /etc/bluetooth/main.conf > 0-main-conf-active.txt
cp -a /etc/bluetooth/main.conf                  0-main.conf.orig
cp -a ~/.config/wireplumber/wireplumber.conf.d/zz-shokupan-bluetooth-headset.conf 0-zz-shokupan.conf.orig
systemctl status bluetooth --no-pager         > 0-bluetooth-status.txt
journalctl -u bluetooth -n 200 --no-pager     > 0-bluetooth-journal.txt
"$PROBE" $D > 0-mdr-reads.log
```

Record by hand: the active card profile and codec (A2DP AAC, or HFP mSBC),
which hosts the Sony app shows as connected, and whether the phone is
currently playing.

Gate: the MDR log shows `connection_mode_capability`, `listening_mode`, the
battery lines and the paired-device list, and the file
`0-main.conf.orig` exists. If the probe fails, stop. Do not go on without a
baseline.

**Pairing risk to know before step 3:** the buds hold 7 pairings. Changing
connection mode on Sony buds can disconnect, and in some cases require
re-pairing on one or more hosts. The baseline lists them. Writing down which
of them are used daily (the phone, this desktop) tells the owner what he must
re-pair.

## Step 1. Check the kernel and controller (READ)

Answers the first half of question 1 without touching anything.

```sh
btmgmt info | grep -E 'supported settings|current settings'   # want cis-central, cis-peripheral
journalctl -k -b --no-pager | grep -iE 'iso|cis|ibt|Bluetooth: hci0' | tail -40
uname -r
```

Expected: `cis-central` in both lists. A missing flag ends the test with
"no on this adapter or kernel" for question 1.

## Step 2. OWNER: enable BlueZ LE Audio and the `lc3` codec (S1, S2)

Needs the owner's go. This is the system change AGENTS.md reserves for him.

Before:

```sh
bluetoothctl show | grep -iE 'Roles|UUID|Experimental'
busctl --system get-property org.bluez /org/bluez/hci0 org.bluez.Adapter1 ExperimentalFeatures 2>&1
grep -nE '^\s*(Experimental|KernelExperimental)' /etc/bluetooth/main.conf
grep -n bluez5.codecs ~/.config/wireplumber/wireplumber.conf.d/zz-shokupan-bluetooth-headset.conf
```

Do (owner, editing by hand):

1. In `/etc/bluetooth/main.conf` under `[General]` set
   `Experimental = true` and
   `KernelExperimental = 6fbaf188-05e0-496a-9885-d6ddfdb4e03e`.
2. In the shokupan WirePlumber file add `lc3` to the `bluez5.codecs` array.
3. `sudo systemctl restart bluetooth` (drops all links; the buds reconnect
   by themselves, or `bluetoothctl connect $D`).
4. `systemctl --user restart wireplumber`.

After, the config files. Show the exact lines changed, and nothing else may differ from step 0:

```sh
diff -u 0-main.conf.orig /etc/bluetooth/main.conf
diff -u 0-zz-shokupan.conf.orig ~/.config/wireplumber/wireplumber.conf.d/zz-shokupan-bluetooth-headset.conf
```

Expected: the first diff has exactly two added lines, `Experimental = true`
and `KernelExperimental = 6fbaf188-05e0-496a-9885-d6ddfdb4e03e` (an
uncommenting of the existing `#Experimental = false` and `#KernelExperimental
= false` lines counts, shown as one removed and one added each). The second
has exactly one changed line, the `bluez5.codecs` array with `lc3` added. Paste both
diffs into the log. Any other difference is a failed step: run Undo A.

After (must all hold, or run Undo A):

```sh
bluetoothctl show | grep -iE 'Roles|UUID'                       # now lists LE Audio UUIDs
busctl --system introspect org.bluez /org/bluez/hci0 | grep -i experimental
busctl --system tree org.bluez | grep -i -E 'sep|pac'           # BAP endpoints appear
journalctl -u bluetooth -n 50 --no-pager | grep -iE 'iso|bap|pacs|error'
bluetoothctl info $D | grep -E 'Connected|Paired'               # buds back, still paired
```

Rollback gate: if the buds do not come back on Classic with the same card
profile as step 0, go to Undo A.

## Step 3. OWNER: switch the buds to LE Audio

Needs the owner's go. This is the step that can drop the connection and may
require re-pairing on this machine.

The buds' Bluetooth connection mode is changed in Sony's app on the phone.
(`knowledge/xm6-mdr-reads.md`: the buds report three Classic priority
modes over MDR, and LE Audio is a separate setting; we have not seen how the
app changes it, and the app's menu wording is the owner's to supply.) The
owner switches it, and writes down what the app says it will do (reconnect,
re-pair, disconnect other devices).

Before: step 0 log. After, within a minute, no commands changing anything,
only these reads:

```sh
bluetoothctl info $D | grep -E 'Connected|Paired|UUID'
pactl list cards | grep -A60 xx_xx_xx | grep -E 'Active Profile|Profiles:|bap|codec'
journalctl -u bluetooth -n 80 --no-pager
"$PROBE" $D > 3-mdr-reads.log   # question 2
```

Three outcomes, each recorded:

- The buds reconnect to this machine by themselves, and a BAP profile appears
  on the card. Go on to step 4.
- The buds disconnect and do not return. Check `bluetoothctl devices Paired`.
  If they are not listed, the pairing was dropped by the buds: this machine
  must re-pair (step 3b). Record it as a finding, since it is the cost of
  LE Audio.
- The buds reconnect on Classic only (no BAP profile). Read
  `journalctl -u bluetooth` for `Failed to set CIG parameters` or similar and
  stop with "no" for question 1. Go to Undo B.

### Step 3b. OWNER, only if the pairing was dropped: re-pair

This is the riskiest step in the plan: `bluetoothctl remove` deletes this
machine's pairing key, and it cannot be restored from a file. The only way
back to the Classic pairing is a fresh pair, which needs the buds in pairing
mode and the owner at the buds. Do not start without that.

Before (READ), and save it:

```sh
bluetoothctl devices Paired | tee 3b-paired-before.txt        # is $D listed?
bluetoothctl info $D | tee 3b-info-before.txt                 # Paired, Bonded, Trusted, Connected, UUIDs
cmp <(grep -E 'Paired|Bonded|Trusted' 3b-info-before.txt) <(grep -E 'Paired|Bonded|Trusted' 0-bluetoothctl-info.txt) \
  || echo "state differs from step 0: read both files before going on"
journalctl -u bluetooth --since '-5 min' --no-pager | grep -iE 'auth|pair|key|bond' | tail -20
```

Decide from the read:

- `$D` is listed and `Paired: yes`: do not remove it. Try
  `bluetoothctl connect $D` once and read it back. The pairing is intact and
  step 3b does not apply. Go back to step 3's outcomes.
- `$D` is listed with `Paired: no`, or the log shows an authentication
  failure or a rejected key: the stale entry is the problem. Go on.
- `$D` is not listed: skip `remove` and go to the pair commands.

Do (owner; the buds in pairing mode, case open, button held per the Sony
manual):

```sh
bluetoothctl remove $D          # only for the stale entry case above
bluetoothctl scan on            # wait until $D appears, then: scan off
bluetoothctl pair $D && bluetoothctl trust $D && bluetoothctl connect $D
```

After (READ):

```sh
bluetoothctl info $D | grep -E 'Paired|Bonded|Trusted|Connected'
pactl list cards | grep -c xx_xx_xx
```

Done only when `Paired: yes`, `Trusted: yes`, `Connected: yes`, and the card
is listed.

**Stop condition.** If `pair` fails after `remove` (a timeout, `AuthenticationFailed`,
`org.bluez.Error.*`, or the buds not showing up in the scan), stop. Do not
retry more than twice, do not remove any other device, and do not change
config. Record the exact error text and `journalctl -u bluetooth` for that
minute. Then:

1. Make sure the buds are in pairing mode (the buds' own reset gesture is in
   the Sony manual; it is the owner's call to use it, since a reset may wipe every
   pairing on the buds, including the phone; check the manual first).
2. Undo B step 1 on the phone side: switch the buds back to the Classic
   connection in Sony's app if it still reaches them, then try the pair
   commands above once more.
3. Still failing: Undo A for the config, leave the buds unpaired with this
   machine, and report. The state to describe: "buds unpaired here; the
   phone still holds its pairing". This machine's other devices are
   unaffected, and the buds work on the phone meanwhile.

The way back to the Classic pairing is exactly the pair commands above, with
the buds' LE Audio setting switched back to Classic first (Undo B). No file
holds the old key.

## Step 4. Question 1: does the AX210 set up CIS? (READ)

```sh
journalctl -u bluetooth --since '-5 min' --no-pager | grep -iE 'bap|iso|cig|cis|transport|stream'
journalctl -k --since '-5 min' --no-pager | grep -iE 'iso|cis|hci0'
pactl list cards | grep -A80 xx_xx_xx | grep -E 'Active Profile|bap'
wpctl status | sed -n '/Audio/,/Video/p'
pw-dump | grep -iE 'bap|lc3|bluez' | head -30
```

Optional, needs root (owner's go): `sudo btmon -w 4-btmon.snoop` during a
playback, then `btmon -r 4-btmon.snoop | grep -E 'Set CIG Parameters|Create CIS|Status'`.
The MT7925 failed at HCI LE Set CIG Parameters (PLAN.md). A `Success` status
on both CIG parameters and Create CIS is the yes for question 1.

Play a sound to the buds (`pw-play /usr/share/sounds/freedesktop/stereo/bell.oga`
or any short file). The buds make the sound, and `pactl list cards` shows a
BAP/LC3 codec in the active profile. Record the codec the card reports.

## Step 5. Question 2: does MDR work in LE Audio mode? (READ)

```sh
"$PROBE" $D > 5-mdr-reads.log
diff <(grep -E 'reply' 0-mdr-reads.log) <(grep -E 'reply' 5-mdr-reads.log)
journalctl -u bluetooth --since '-2 min' --no-pager | grep -iE 'rfcomm|sdp|956c7b26'
```

Outcomes: the same reads succeed (yes, MDR stays on Classic RFCOMM); the SDP
lookup fails or channel 9 is gone (control moved to GATT, so m2 needs a
different transport: report and stop); or the reads work but with different
values. Also record whether `connection_mode_capability` and
`lea.status.*` replies changed. The `lea.status.0x00` reply was `00 02 02`
on Classic and is the likeliest field to differ.

## Step 6. Dictation test: does the mic work without HFP, and how long to start? (READ plus a recording)

This is the pain-point-2 measurement. It records the buds' mic for a few
seconds. It changes no setting. The profile change, if one happens, is
WirePlumber's own response to a recording stream.

```sh
pactl list sources short | grep -i bluez            # note whether a BAP source exists before recording
pactl list cards | grep -A80 xx_xx_xx | grep 'Active Profile'   # before
date +%s.%N > 6-t0.txt
timeout 8 pw-record --target "$(pactl list sources short | awk '/bluez_input.*xx_xx_xx|bluez_input.*58_18/{print $2; exit}')" 6-mic.wav
date +%s.%N > 6-t1.txt
pactl list cards | grep -A80 xx_xx_xx | grep 'Active Profile'   # after
python3 -I - <<'PY'
import wave, struct
w = wave.open('6-mic.wav'); n = w.getnframes(); r = w.getframerate(); ch = w.getnchannels()
data = w.readframes(n); s = struct.unpack('<%dh' % (n*ch), data)
first = next((i for i, v in enumerate(s) if abs(v) > 200), None)
print('rate', r, 'seconds', n/r, 'first non-silent sample at', None if first is None else first/ch/r, 's')
PY
```

`wpctl`/`pw-record` start time minus the first non-silent sample is the mic
start-up time. Speak a sentence right after starting, then repeat three
times and report the range. Compare with the Classic baseline
(HFP, mSBC) taken the same way in step 0 if the owner wants a number: record
one run **before** step 2 with the same command, and note the profile change
A2DP to HFP.

Also record, during the recording: whether playback audio stays at the
same quality (does the output drop to call quality?), and the active profile
name before and after (a `bap-duplex`-like profile means no HFP).

Outcomes: the recording is audible and non-silent and the profile never
became HFP (yes); the recording is silent or the source is missing (no);
WirePlumber did not create a source until a manual profile selection (stop
and report, owner decides).

## Step 7. Questions 3 and 4: multipoint and the phone (READ plus OWNER on the phone)

On this machine (READ):

```sh
"$PROBE" $D | grep pairing_list
```

The paired-device list shows which hosts are connected (the status byte).
`knowledge/xm6-mdr-reads.md` notes the meaning is inferred. Confirm it on
the phone.

On the phone (OWNER, no command; each is observation only):

1. With the buds in LE Audio and connected to this machine, does the phone
   show the buds as connected? Which connection type does the app show?
   (Question 3: does multipoint survive LE Audio.)
2. Is the phone itself set to LE Audio for the buds, or to "stable
   connection"? Does it keep LE Audio when this machine is also connected, or
   fall back? (Question 4. The owner reported the fall-back before.)
3. Play audio on the phone, then on this machine, and say which one the buds
   take, and whether either interrupts the other.

Record each answer verbatim.

## Undo

Run the smallest one that gets back to the step-0 state. After every undo,
rerun the "Step 0 reads" and diff against the `0-*` files.

### Undo A: system config only (the buds were never switched)

1. Owner restores `/etc/bluetooth/main.conf` from `0-main.conf.orig` and the
   shokupan WirePlumber file from `0-zz-shokupan.conf.orig`.
2. `sudo systemctl restart bluetooth`, then
   `systemctl --user restart wireplumber`.
3. Read back: `diff 0-main.conf.orig /etc/bluetooth/main.conf` is empty,
   `bluetoothctl info $D` shows connected, and the card profile matches
   `0-pactl-cards.txt`.

### Undo B: the buds were switched to LE Audio

1. Owner switches the buds back to the Classic connection in Sony's app (the
   same menu as step 3), and records what the app says.
2. Read back with `bluetoothctl info $D`, `pactl list cards` and the probe.
   The probe should show `codec=AAC` and `Priority on stable connection`
   (`E7 05 01`) again, the same as `0-mdr-reads.log`.
3. If the connection does not come back, re-pair with step 3b. The baseline
   `0-paired.txt` says which hosts need it.
4. Then run Undo A.

### If it still does not return to the baseline

Stop and ask the owner. Do not remove other pairings from the buds. Other
hosts' pairings are listed in `0-mdr-reads.log` (names and MACs are in the
owner's private copy, not committed).

## What to write down afterwards

`knowledge/xm6-le-audio.md` (a separate PR, after the owner's run):

- Q1: yes or no, the codec, and the btmon status lines if captured.
- Q2: same reads or not, with the diff.
- Q3 and Q4: the owner's answers.
- Dictation: profile before and after, start-up time (range over three runs),
  any change in playback quality, and the Classic baseline if taken.
- The cost: whether a re-pair was needed, which hosts, and how long the whole
  switch took.

The ADR choosing LE Audio first, Classic only, or both is written from that
file, by the docs lane. Nothing in this plan edits an ADR.

## Open items for the owner before saying go

- Is there a call or meeting window where dropping all Bluetooth for a few
  minutes is fine?
- Is it acceptable that the buds may need re-pairing on this machine, and on
  the phone if the app says so?
- Do you want the optional `btmon` capture (needs `sudo`)?
- Do you want the Classic dictation baseline taken first (one extra
  A2DP to HFP switch, which is the failing case in
  `knowledge/xm6-hfp-switch-failures.md`)?
