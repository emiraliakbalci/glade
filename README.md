# Glade

A living pixel-art forest clearing behind your desktop icons.

![The same forest on a summer day, an autumn evening and a winter night](docs/images/glade.png)

Glade replaces your desktop picture with a small forest that lives by your clock. The sun rises and sets, the moon has its real shape, leaves turn and fall, and snow builds up in winter. The grass bends away from your mouse, and on summer nights there are fireflies.

Rabbits, deer and birds come and go. They are shy: move slowly or hold still, and they learn to trust you. A fox comes by in the evening. A cat and a dog visit from next door: the dog chases your mouse, and brings back the stick when you click near it. Butterflies, bees, dragonflies, ladybugs and snails live here in the warm months.

**Early version.** Weather and little god powers are planned. See [the plan](docs/PLAN.md).

## Try it

You need Windows and [Rust](https://rustup.rs).

```
cargo run --release
```

Glade puts a small pine tree next to the clock. Click it to choose a time of day, pause or close. Closing brings your own desktop picture back.

| Command | What it does |
| --- | --- |
| `glade` | Starts the forest |
| `glade --quit` | Closes the running forest |
| `glade --snapshot picture.bmp date=2027-10-15 hour=18 seed=3` | Saves one picture without touching the desktop |

## Good to know

- It stops drawing when a window covers the whole desktop.
- It uses no internet and collects nothing.
- It fills the main screen only, for now.
- Seasons follow the northern half of the world.
- Tested on Windows 10. Windows 11 should work but has not been tested.

## Licence

[MIT](LICENSE)
