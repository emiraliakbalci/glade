# Glade

A living pixel-art forest clearing behind your desktop icons.

![The same forest on a summer day, an autumn evening and a winter night](docs/images/glade.png)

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

Pick Settings in the tree icon menu and a signpost appears in the forest. There you choose how many animals come, how often the weather changes, how much power Glade uses, the season or the southern half of the world, and how the mouse works. You can also begin with a new forest there, and bring the old one back.

**Early version.** See [the plan](docs/PLAN.md).

## Try it

You need Windows and [Rust](https://rustup.rs).

```
cargo run --release
```

Glade puts a small pine tree next to the clock. Click it to choose a time of day or the weather, open the settings, pause, start Glade with Windows, or close. Closing brings your own desktop picture back.

| Command | What it does |
| --- | --- |
| `glade` | Starts the forest |
| `glade --quit` | Closes the running forest |
| `glade --autostart on` | Starts Glade when you sign in to Windows (`off` stops that) |
| `glade --snapshot picture.bmp date=2027-10-15 hour=18 seed=3` | Saves one picture without touching the desktop |

## Good to know

- It stops drawing when a window covers the whole desktop.
- It uses no internet and collects nothing.
- Your forest is kept in one small text file: `%APPDATA%\Glade\forest.txt`. Delete it while Glade is closed to start over.
- It fills the main screen only, for now.
- Seasons follow the northern half of the world.
- Tested on Windows 10. Windows 11 should work but has not been tested.

## Licence

[MIT](LICENSE)
