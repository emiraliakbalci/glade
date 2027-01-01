# Glade

A living pixel-art forest clearing behind your desktop icons.

![A day in the forest: sunrise, planting a seed with the tool wheel, rain, a rainbow, and a night with fireflies](docs/images/glade.gif)

Glade replaces your desktop picture with a small forest that lives by your clock. The sun rises and sets, the moon has its real shape, leaves turn and fall, and snow builds up in winter. The grass bends away from your mouse, and on summer nights there are fireflies.

Rabbits, deer and birds come and go. They are shy: move slowly or hold still, and they learn to trust you. A fox comes by in the evening. A cat and a dog visit from next door: the dog chases your mouse, and brings back the stick when you click near it. Butterflies, bees, dragonflies, ladybugs and snails live here in the warm months.

Hold the left mouse button on an empty part of the desktop and a wooden wheel opens:

| Tool | What it does |
| --- | --- |
| Rain cloud | Rains where you carry it. Grass turns greener, hidden flowers open, hollows fill. In winter it snows. |
| Seeds | Plants a surprise: flowers, a berry bush, a pine or a leafy tree. Trees need about a week to grow big. |
| Treats | Animals come to eat, and trust you sooner. |
| Shovel | Digs hollows that fill with water, and takes out what you planted. |
| Raise | Makes small hills, and fills hollows. |

The tool hangs at your mouse and every click uses it. Pick the middle of the wheel to put it away, or leave the mouse alone for ten seconds.

Icons in the way? Double-click an empty part of the desktop to hide them, and again to bring them back. They also come back when you close Glade.

The forest has its own weather: showers, snow, thunderstorms far behind the hills, morning mist, windy days, and a rainbow when the sun comes back. Animals wait under the trees until the rain is over. After many dry days the grass turns yellow and the pond shrinks, and after a lot of rain it spills over. It always recovers, and you can help: water it, plant trees, or dig ponds that take up extra water.

Pick Settings in the tree icon menu and a signpost appears in the forest. There you choose how many animals come, how often the weather changes, how much power Glade uses, the season or the southern half of the world, how the mouse works, and whether the background of the taskbar is see-through. You can also begin with a new forest there, and bring the old one back.

The forest can also be heard: wind, rain, far thunder, birds in the morning, crickets and an owl at night, and the animals that visit. Sound is off at first. Click the tree icon, pick Sound, and choose Quiet, Normal or Loud. It fades out while windows cover the desktop, and while music, a video or a call plays.

**Early version.** See [the plan](docs/PLAN.md).

| | |
| --- | --- |
| ![Autumn evening](docs/images/autumn.png) | ![Winter](docs/images/winter.png) |
| ![A thunderstorm far behind the hills](docs/images/storm.png) | ![Morning mist](docs/images/mist.png) |
| ![The tool wheel](docs/images/wheel.png) | ![The signpost with the settings](docs/images/settings.png) |

## Get it

1. Download `glade.exe` from the [releases page](https://github.com/emiraliakbalci/glade/releases).
2. Start it. Glade asks once whether it should move in: it copies itself to your own programs folder and adds itself to the Start menu. If you say no, it just runs from where it is.

Windows may say that it does not know this program, because it is new and not signed. Click "More info" and then "Run anyway", or build it yourself from the source below.

To remove it, open the Windows settings, go to Apps and choose Glade. It asks whether you want to keep your forest.

Glade puts a small pine tree next to the clock. Click it to choose a time of day or the weather, open the settings, pause, start Glade with Windows, or close. Closing brings your own desktop picture back.

## Build it yourself

You need Windows and [Rust](https://rustup.rs).

```
cargo run --release -- --here
```

| Command | What it does |
| --- | --- |
| `glade` | Starts the forest |
| `glade --here` | Starts it without asking to move in |
| `glade --install` and `glade --uninstall` | Moves in or out |
| `glade --quit` | Closes the running forest |
| `glade --autostart on` | Starts Glade when you sign in to Windows (`off` stops that) |
| `glade --snapshot picture.bmp date=2027-10-15 hour=18 seed=3` | Saves one picture without touching the desktop |

## Good to know

- It stops drawing when a window covers the whole desktop.
- It uses no internet and collects nothing. To look for a new version, click the version in the tree icon menu: that opens the releases page in your browser.
- While its sound is on, it asks Windows how loud other programs are, to make room for them. It never hears what they play, and it never uses the microphone.
- Every sound is made by Glade itself while it runs. There are no recordings.
- Your forest is kept in one small text file: `%APPDATA%\Glade\forest.txt`. Delete it while Glade is closed to start over.
- The see-through taskbar is off at first. Only its background changes, never its buttons, icons or clock. It is made for Windows 10 and may do nothing on Windows 11.
- It fills the main screen only, for now.
- It is small: one file under 1 MB, about 9 MB of memory, and about 2% of one processor core on the computer it was made on.
- Tested on Windows 10. Windows 11 should work but has not been tested.

## Licence

[MIT](LICENSE)
