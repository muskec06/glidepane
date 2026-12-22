# Troubleshooting

The messages below are what `glidepane` prints on stderr.

## `cannot take the display (...); is a compositor running?`

Another program holds the DRM master: a desktop (GNOME, Weston, a display
manager) or a second `glidepane run`. Stop it (`sudo systemctl stop
display-manager`, or the unit that starts it) and run again, as root.

## `no usable display` or `/dev/dri: ... (no DRM devices)`

The kernel has no display driver for the board, or the display is not
connected. `ls /dev/dri` should list a `cardN`; when there are several,
`--device /dev/dri/cardN` picks one. `no mode WxH on a connected display`
lists the modes the display has; pass one of them to `--mode`, or leave
`--mode` out.

## `the display offers none of XRGB8888, XBGR8888, RGB565 (it has: ...)`

The display controller has none of the pixel formats Glidepane draws. The
message lists the formats it has; please open an issue with that line and
the board's name.

## `the screen (WxH, turned ...) does not fit the mode`

A `--scale` you gave makes the screen larger than the display. Leave
`--scale` out (`auto` shrinks a screen to fit) or use `--scale fit`.

## `font Inter not found: ...`

The program found no Inter fonts. The archive and the .deb carry them; after
`cargo install`, install them (`sudo apt install fonts-inter`), put the Inter
files in a `fonts` folder next to the program, or set `GLIDEPANE_FONTS` to a
folder that has them.

## Touch goes the wrong way

The panel is mounted turned against the display: try `--touch-rotate 90`,
`180` or `270` until a tap lands under the finger. `--rotate` turns picture
and touch together; use it when the whole display is mounted on its side.

## `no touch screen or keyboard found`

No device under `/dev/input` is a touch screen or keyboard, or the user may
not read them (run as root, or add the user to the `input` group). A touch
device that reports itself as a touchpad is not used; name it with
`--input /dev/input/eventN`.

## A screen does not load

`glidepane check FILE` prints every error with its line and column, and
`glidepane lint FILE` the layout problems; both exit non-zero on a problem.
The [tools guide](tools.md) has the other commands.
