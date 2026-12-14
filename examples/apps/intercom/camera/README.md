# Door camera clip

`000.jpg` … `099.jpg`: ten frames a second of a 10-second clip, 480 x 270,
made with Google Gemini (AI-generated) for this example by the project
author. The person in it is fictional; there is no audio, text or logo.
Frame 0 is the empty entrance; the courier presses the bell at frame 38
(`BELL_FRAME` in crates/glidepane/examples/apps/intercom.rs) and waits
from frame 60.

Rebuilt from the source video with:

```bash
ffmpeg -i intercom.mp4 -an -vf "fps=10,scale=480:270:flags=lanczos" -q:v 8 -start_number 0 %03d.jpg
```
