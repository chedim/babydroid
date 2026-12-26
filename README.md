# babydroid

An Android app that is Memo's face: the babyos text UI (a character drawn as a grid of glyph cells, green phosphor with an amber accent), live from a seat running on another machine.

**IN PROGRESS: slice 1, local commits on `main`, not released, not pushed. Built, the tests pass and the app installs on the Fossibot F116 Pro; it has not been seen on the phone yet (the phone was locked behind its screen lock).** Everything numeric or visual below is a **proposal, not approved** unless it says it is the operator's choice.

The babyos UI is the text UI of the Legion's console (the face and the graph view); the page is a different surface. Design of the face: `docs/face-renderer.md` and `docs/console-face.md` in the membrane repository. The drawing is the Rust crate `graphlink-face` (graphlink repository, `graphlink-face/`), the same cells as the console; the characters are data (`characters.json`, the graphlink copy is canonical).

## What exists (slice 1)

- **The face on the screen.** `face/` is a small Rust crate (`babydroid-face`) that wraps `graphlink-face` and the animator below and is loaded by the app as `libbabydroid_face.so` through JNI. `android/` is the app: one activity, one view that draws the frame cell by cell (a glyph of the 16-glyph ramp ` .'`:-~=+*oxX#%@` per cell; the head layer in green, the accent layer in amber).
- **Live from the seat.** Once a second the app reads Memo's face file from the seat's door:

  ```
  POST <seat>/mcp   Authorization: Bearer <token>
  {"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"entity_read","arguments":{"spec":"Face:main","props":["mood_file","status_file"]}}}
  ```

  The answer is a text `Face:main` then `mood_file = <json>` then `status_file = <text>` (one line each). `mood_file` is `{"word","weights","dials","paused","at"}` and `status_file` is `memo: <state>` (docs/console-face.md, section 5f). The app reads entities and writes none; the UI never calls an Android API for the seat's state.
- **No seat paired: a demo.** Until an address and a token are entered the face cycles through the moods by itself and the status bar says `demo (no seat paired)`.
- **The pause.** `"paused": true` in `mood_file` shows `paused` in the status bar and draws the face dimmed. The console turns the character's back to us (docs/console-face.md, "the paused seat turns its back"); that rear view is not in the Rust crate yet (`reference/rear.py` only), so this app does not draw it.
- **A seat that is gone.** A `mood_file` whose beat (`at`) has stood still for 20 s (four beats: the console's `MOOD_STALE`, counted on the phone's own clock, never against the time of day), a failed call or a refused token show the status line `seat not answering` and keep the last face.

## The grid and the look (proposals)

| | |
|---|---|
| cell | 8 by 16 px; columns = screen width / 8, rows = screen height / 16 (the Fossibot, 540 by 1172 upright: 67 columns, 73 rows; turned, 1172 by 540: 146 columns, 33 rows) |
| the layout | the console's: row 0 the status bar, rows 1 to `rows - 4` the canvas, row `rows - 3` the subtitle (the last two rows spare) |
| the face | a square box (a cell is twice as tall as wide) as large as the canvas allows: `min(canvas rows, columns / 2)` rows and twice as many columns; the visible head (the cells of the neutral pose) is centered in the canvas, across and down, and lies wholly inside it |
| status bar, subtitle | row 0: `memo: <state>`; the subtitle row: the line Memo says (slice 2) |
| colours | the head layer green (`#33ff66`), the accent layer amber (`#ffb000`), 16 steps of brightness each; black background |
| the font | the system monospace face for now (a bundled one is open decision 3) |
| the animator | `poses.json` (the console's `POSES`, word to pose) blended over the three heaviest words of `weights`; a blink every few seconds at the blend's blink rate; no head turn, no touch (slices after this) |
| the poll | once a second (the seat writes the file every 5 s) |

The animator is Rust in this crate and not a c1f pack: that deviates from "behaviour is c1f" (docs/porting-brief.md) and is flagged for the operator (open decision 2).

## Turning the phone

The activity is not recreated when the phone turns (`configChanges` in the manifest): the same view gets the new size, the grid is worked out again from it and the face is laid out again in the new canvas (centered, whole). What the face is showing does not reset: the mood the seat last sent and the clock the blinks and glances run on belong to the face's state, which a resize keeps (`Screen::resize`); the next frame is the same moment of the same mood on the new grid. A size too small to draw a head keeps the old grid. The accelerometer roll of the console (the head rolling with the device) is not part of this slice.

## Over the lock screen

The activity asks to be shown above the keyguard and to turn the display on when it starts or comes to the front (`setShowWhenLocked`, `setTurnScreenOn`), so a phone that is locked still shows Memo's face. It does **not** unlock anything: the keyguard stays where it is, a swipe still asks for the PIN or the pattern, and the app never asks to dismiss it (no `requestDismissKeyguard`, no `KeyguardManager`, no `FLAG_DISMISS_KEYGUARD`; a test reads the sources for them) and never touches the lock settings. While the phone is plugged in the app keeps the screen on; on the battery it lets the screen time out (a proposal). The flags are read from one place, `ScreenPolicy`.

## Is the phone's face Memo's face? (findings, nothing built: the operator decides)

1. **The character.** The Lenovo's player draws `bit`: its own `~/face/character.json` says `{"name": "bit"}`, and the seat's `Face:main.character` also reads `bit` (read through the same `entity_read` the app uses). The phone draws the **baby**: the crate draws only a character whose constants it has all ported and refuses `bit` (`SQUARENESS is not ported yet`). So the faces differ first of all in who they are. The console's player does not read the seat's `Face:main.character` (it reads its own file, docs/console-face.md), so the seat cannot change the console's character today either. The phone can read `Face:main.character` today the same way (`props: ["character"]`); drawing what it names needs the crate to draw it. The operator's direction is that the character is an entity on the graph (`Character:<name>` holding its constants, `Face:main.character` naming it, the console and the phone reading the one entity); not built.
2. **Mood and age.** The same source: the Lenovo player reads `mood.json`, which the seat writes from `Face:main.mood_file` every 5 s, and the phone reads `Face:main.mood_file` itself once a second: the same word, blend, dials and pause, at most a beat apart. The age (`Face:main.age_file`, `0.406` when read) is read by the console's player only while the character is `aging`; `bit` is not, and the phone does not read it.
3. **The animation's phase.** The console's glances and blinks come from the player's random numbers and the phone's from a hash of the clock (`animator.rs`): they are never frame for frame equal, and the console has more (the head's turn toward the graph's activity, Bit's flip, the bored activities, the touch gaze) that the phone does not. "Synchronized" can mean the same character, mood blend, dials, pause, status line and age; it cannot mean the same blink instants unless both draw from one seed. To make the phases equal: the seat publishes a pose or a seed with the beat (a seat change, both players reading it and both animators made deterministic in the same way: the console's random glances replaced), or both derive them from the seat's clock (the phone's clock offset to the seat's must be known, and the 5 s beat is too coarse for a blink). Unmeasured; each costs the console player's rewrite of its random parts.

## What the babyos text UI has besides the face (an order, each a proposal)

| part | the Lenovo's player | the phone | slice |
|---|---|---|---|
| status bar | built | `memo: <state>` (slice 1) | done |
| subtitle (Memo's words, pokes, cue and battery lines) | built | none | 2 |
| a way to write: tap, a text box, a message | the console has the touch mic button, no text box | none | 2 |
| the mic button (floating, bottom left) and the voice | built | none | 3 (needs open decision 5) |
| the character `bit`, and the others | built, 32 characters | the baby only | 4 (the crate ports `SQUARENESS` and the rest) |
| the paused seat turns its back (the rear view) | built in the reference, in progress | a dimmed face once the seat sends `paused` | 4 |
| toasts and the boops on touch | built | none | 5 |
| the graph view | built, the largest part | none; needs the graph's data over the link and its own drawing | 6, a design of its own |
| head turn, Bit's flip, the bored activities, battery states, cues and their sounds, the roll | built | none | after open decision 2 (where the animator lives) |

## Pairing and the token

Two ways, both keep the address and the token in the app's private storage (no backup: AndroidManifest.xml); nothing is in the repository and nothing is logged.

1. **The form.** Long-press the screen (it is also shown when nothing is paired), type `host:port` and the token once.
2. **The file** `files/pairing` in the app's private folder: the address on the first line and the token on the second (blank lines and lines starting with `#` are ignored). The app reads it each time it starts and it wins over the form. A debug build lets the person who owns the seat put it there from their own shell without touching the phone's screen, with the token going through a pipe and never through an argument or the terminal:

   ```sh
   { echo 192.168.1.193:4097; ssh <seat machine> cat <path of the seat's admin.token>; } \
     | adb -s <phone> shell "run-as ai.babydroid sh -c 'mkdir -p files; umask 077; cat > files/pairing'"
   ```

   then `adb -s <phone> shell am force-stop ai.babydroid` and start the app again.

**The scope of the token (open decision 1).** The only token the seat's door has today is the admin token, so a paired phone holds admin rights over the seat, to read `Face:main` and nothing more it does. A token that may only read `Face:main` does not exist. Until it does, pair only a phone the owner trusts, and forget the pairing (`demo` in the form, or delete the file and force-stop) when it is lost.

## Build, test, install

Needs the Android SDK and NDK (`~/Library/Android/sdk`), JDK 17, `rustup target add aarch64-linux-android`, and the graphlink repository checked out next to this one (`../graphlink`: until `graphlink-face` is on crates.io at the version this pins, the crate depends on it by path).

```sh
(cd face && cargo test)                       # goldens at the phone's grids, the animator, the JNI table
android/scripts/build.sh                      # cargo (arm64) then gradle assembleDebug
android/scripts/test.sh                       # the link client's unit tests (JVM)
adb -s <phone> install -r android/app/build/outputs/apk/debug/app-debug.apk
```

`face/tools/gen_golden.py` regenerates `face/tests/golden/phone.json` from the Python reference renderer (`graphlink-face/reference/`), so the Rust frames are proved cell for cell at the sizes this app uses.

## Slice 3, the voice (not built, not decided)

The phone has a microphone. The speech-to-text can run in two places, and the choice is the operator's:

| | on the phone | on the Lenovo (the voice peer, docs/voice-presence.md) |
|---|---|---|
| audio | never leaves the phone (docs/voice-presence.md: audio stays on the machine that captured it) | streams over the LAN to the peer: the operator allowed frames to peers inside the house, audio is the same kind of question |
| cost | phone CPU and battery; the model's size on the phone; quality depends on the phone's recogniser | the LAN must carry the audio (a cleartext stream unless the link is encrypted); the Lenovo pays the CPU |
| works when the seat is away | yes | no |
| what reaches the seat | text rows (`POST /membrane/chat/message`, `via` the app's name) | the same rows, made by the peer |

Unmeasured: latency, battery and accuracy of either. Nothing of this is built.

## Open decisions

1. The token's scope (a read-only token for `Face:main`, or the admin token on the phone for now).
2. The animator in Rust here, or in the c1f pack that docs/face-renderer.md plans for all surfaces.
3. A bundled monospace font (which one, its licence) or the system's.
4. The look: the two colours, the cell size, the face's size on a tall screen (the rest of the screen is the graph view, later).
5. Where the speech-to-text runs (slice 3).
6. The door is plain http on the home network, so the app permits cleartext to any host (`network_security_config.xml`) and the token crosses the network in clear; a TLS front for the door would close it.
