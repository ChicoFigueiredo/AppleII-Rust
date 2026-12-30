# Joystick and mouse

The Apple II reads two joysticks (analog paddles) and up to three buttons through the game port. The program offers several sources for each joystick. You choose them in the configuration (input page) or in the saved settings.

## Joystick sources

| Source | Joystick 0 | Joystick 1 | How it works |
|---|---|---|---|
| Disabled | yes | yes | No joystick connected |
| PC Joystick #1 / #2 | yes (#1, first controller) | yes (#2, second controller) | Gamepad detected by the system |
| PC Joystick #1 Thumbstick 2 | no | yes | Joystick 1 uses the right stick of the first controller |
| Keyboard (cursors) | yes | yes | The arrow keys move the joystick |
| Keyboard (numpad) | yes | yes | Numeric keypad |
| Mouse | yes | yes | The mouse over the screen moves the joystick |

On screen, joystick 0 appears as "Joystick 1:" and joystick 1 as "Joystick 2:". The two joysticks cannot both use the keyboard at the same time, nor both use the mouse. With a mouse card inserted, the Mouse source is not offered. If joystick 0 is set to "PC Joystick #1" and no controller is detected, it uses the numeric keypad.

### Controllers (gamepads)

The first two controllers detected are used. The left stick moves the joystick (with a 12% dead zone), and so does the D-pad. The "south" and "west" buttons are button 0, and "east" and "north" are button 1. The program uses the `gilrs` library, which works on Windows, Linux and macOS.

### Keyboard (numpad)

Keys 1 to 9 on the numeric keypad are the eight directions and the center (5), laid out like the keypad itself (7, 8 and 9 on top). `0` or `Insert` is button 0; `.`, `,` or `Delete` is button 1 (these keys do not act as buttons if joystick 1 is on the keyboard). When you release the keys, the joystick returns to the center.

### Keyboard (cursors)

The four arrow keys move the joystick. The buttons are the Alt keys: Left Alt (Open Apple) is button 0 and Right Alt (Solid Apple) is button 1.

### Mouse as joystick

The mouse position inside the Apple picture becomes the joystick position (the whole screen maps to 0 to 255 on both axes). A click on the Apple screen locks the pointer in the window and hides it; **Ctrl+click** or **Shift+click** releases it. The left and right buttons are buttons 0 and 1. With joystick 1 enabled with another source, only the left one counts; if the mouse is joystick 1, the left button is button 1. When there is a mouse card (AppleMouse), the mouse controls the card instead and mouse joystick emulation is no longer used.

## Buttons and the game port

- Button 0 is also Open Apple and button 1 is also Closed Apple, as on real machines.
- On the Apple ][ and ][+ with no joystick configured, buttons 0 and 1 read as pressed, the same as in AppleWin. With joystick 1 disabled and the "SHIFT key mod" option checked, PB2 reads the state of the Shift key (the ][ "Shift key modification").
- The paddles are read by timing: each read of $C070 restarts the counters and the program measures how many cycles the bit takes to change. This is done with the same timing as AppleWin.
- Copy protection dongles on the game port (see "Cards by slot") can fix buttons at a value; use a dongle only with the program it is meant for.

## Apple mouse (AppleMouse)

With the mouse card inserted (usually in slot 4):

- Click on the Apple screen to **capture** the mouse: the computer's cursor is hidden, and relative movements go to the card.
- When the Apple program has turned the mouse on and you push its pointer past a limit, the capture ends by itself and the computer's pointer appears just outside that side of the screen. Going back to the screen captures the mouse again, without a click, and the Apple pointer goes to the point of entry. If the system does not let the program move the pointer, it appears where it was: leave the screen and come back.
- **Ctrl+click** or **Shift+click** releases the mouse, and only another click captures it again; the same happens when the window loses focus.
- The computer's mouse buttons are the card's buttons.

The card options (**Configuration** > **Slots** > **Options...**):

- **Show crosshairs in window's frame** (`show_crosshair`, off by default): while the mouse is captured, four marks around the screen show the column and the row of the Apple pointer. Where there is no frame, the mark is just inside the edge of the screen.
- **Restrict mouse to Apple window** (`restrict_to_window`, off by default): the pointer does not leave by the sides; only **Ctrl+click** or **Shift+click** (or losing focus) releases it.

AppleWin's two options ("Mouse crosshair" and "Mouse restrict to window") of an imported `.ini` or `.reg` go to the mouse card.

## 4Play and SNES MAX

See "Cards by slot". These cards read the computer's controllers through the same gamepad layer described above: the computer's controller 1 and controller 2 are SNES MAX controllers 1 and 2 and 4Play ports 1 and 2, whatever device is chosen for the Apple's joysticks 0 and 1. On the SNES MAX the buttons follow AppleWin's default map (Sony DS4/DualSense): Cross/South = B, Square/West = Y, Circle/East = A, Triangle/North = X, shoulder buttons = L and R, Select and Start; directions come from the left stick and the D-pad. On the 4Play the triggers are the South and East buttons, and ports 3 and 4 are the keyboard: **E/S/D/F** (up, left, down, right) with **Z/X** on port 3, and **I/J/K/L** with **N/M** on port 4. These keys still type on the Apple.
