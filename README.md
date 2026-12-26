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
