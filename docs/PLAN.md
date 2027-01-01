# Glade: the plan

## Answers about the whole project (2027-01-01)

| Question | Answer |
| --- | --- |
| Where it lives | Real wallpaper, behind icons and windows |
| Place | Forest clearing |
| Your role | Playful visitor and little god combined |
| Look | Pixel art (sketch D) |
| Using powers | Hold the mouse on an empty part of the desktop to open a small tool wheel |
| Nature | Soft balance: floods and yellow grass, animals wander off and return, nothing visibly dies |
| Time and weather | Your clock and seasons, and the forest's own weather. No internet |
| Name | Glade |
| Licence | MIT |

## Rounds

The order after round 1 is a proposal. Each round starts with its own questions.

### Round 1: the forest on your desktop (built 2027-01-01)

Answer (2027-01-01): real wallpaper with moving water, wind and clouds, and grass that bends near the mouse. No animals or powers yet.

Checked on Windows 10, one 1920x1080 screen: runs behind the icons, about 2.7% of one processor core while drawing, 0% while covered, about 8 MB of memory, and the old desktop picture returns on closing.

Not checked: Windows 11, several screens, a desktop restart while running, and the tray menu by hand.

Changed from the sketch: the deer, rabbit and birds wait for round 3, because this round has no animals. Added a small tray icon, because the forest needs a way to be closed.

### Round 2: day, night and seasons (built 2027-01-01)

Answers (2027-01-01):

- **Sun times:** change with the season, using typical times. Nothing to set up.
- **Night:** a moon with the real shape of that night, shining on the pond; fireflies on warm nights that drift away from the mouse; rare shooting stars. No pond mist.
- **Seasons:** slow change, day by day. Leaves turn and fall bit by bit, snow builds up, flowers return in spring.
- **Time control:** choices in the tree icon menu: Follow my clock, Morning, Day, Evening, Night.
- **Night look:** A, moonlit blue (`docs/sketches/night.html`), with darker, softer clouds.
- **Winter at its peak:** snow on the trees and in patches on the ground, a partly frozen pond, grass tips that still bend.

Checked on Windows 10: 16 automatic tests, pictures from all four seasons, the moon against six known eclipses, and the real wallpaper with its menu (Day, Evening, Night, Pause and Close).

Not checked: midnight passing for real, and how the movement feels. No shooting star was caught in a picture.

Changed from the plan: the big orange tree is now green in summer and turns in autumn like the others. Falling snow waits for the weather round. Seasons follow the northern half of the world.

### Round 3: first animals (built 2027-01-01)

Answers (2027-01-01):

- **Animals:** rabbits, deer, birds, fox, cat, dog, "animals like this", and also bugs.
- **Reaction:** shy, but they learn. Fast moves scare them. Slow moves let them come closer, and later they can be petted.
- **Night and winter:** they live by the rhythm. Most sleep at night, curled up where they can be found. Fewer in winter, rabbits turn white, tracks in the snow.
- **How many:** a few at a time, usually two to five, sometimes none for a minute.
- **Animal look:** B, round and cute (`docs/sketches/animals.html`).
- **Bugs:** butterflies, dragonflies, bees, ladybugs and snails. Warm months only, not counted in the two to five animals.
- **Cat and dog:** friendly visitors from a nearby home. They trust much faster, and the dog may run after the mouse.
- **Order:** part 1 is rabbits, deer, birds and bugs. Part 2 is fox, cat and dog, improved by feedback on part 1.

Part 1 checked on Windows 10: 23 automatic tests (among them: a fast mouse scares them, a patient mouse makes a friend to pet, they sleep at night and wake in the morning, nobody walks into the pond), pictures by day, night and winter, and the real wallpaper: about 1% of one processor core and 8 MB of memory.

Not checked: how the animals feel with a real hand on the mouse. The distances, speeds and the time it takes to win their trust may need tuning.

Notes: trust is shared by a whole kind and is forgotten when Glade closes, until the saving round. Birds do not stay at night.

Answers for part 2 (2027-01-01):

- **Dog play:** chase and fetch. It runs after the mouse, and a click near it throws a stick that it brings back.
- **Together:** small harmless scenes. The cat sneaks up on birds and butterflies and always misses, the dog makes birds fly up, rabbits keep away from the fox. Nobody gets hurt.
- **Same pets:** always the same grey striped cat and light brown dog.
- **Shyness of part 1:** good as it is. Keep it.

Part 2 checked on Windows 10: 27 automatic tests (new: the dog brings the stick back, it chases until it is tired, the cat sneaks up and always misses, rabbits keep away from the fox), pictures by day, evening and night, and the real wallpaper: about 3% of one processor core and 8 MB of memory.

Not checked: real clicks. Throwing the stick was only tested with a pretend click. Glade cannot tell an icon from the empty desktop, so clicking an icon close to the dog may throw a stick too.

Notes: the fox comes around sunset and may sleep here at night. Cat and dog go home when it gets dark.

### Round 4: the tool wheel, first powers and saving (built 2027-01-01)

Answers (2027-01-01):

- **Powers:** rain cloud (snow in winter), seeds, treats, dig and raise.
- **Using a power:** it hangs at the mouse and each click uses it once. It goes away with the empty middle of the wheel or after ten quiet seconds.
- **Growing:** a sprout within a minute, a small tree the next day, a big one after about a week. Rain helps.
- **Saving:** moved here from round 6. Plants, ground, ponds and trust are kept in one small file on the computer.
- **Wheel look:** A, the wooden ring (`docs/sketches/wheel.html`).
- **Which plant:** a surprise: flower patch, berry bush, pine or leafy tree.
- **Removing:** the shovel. Digging on a planted plant takes it out, raising fills a hole, digging flattens a hill. The first trees and the big pond always stay.

Built (2027-01-01). What changed from the plan, and why:

- Flowers and bushes grow faster than trees: flowers within a few hours, bushes in about a day. Otherwise the first days would look empty.
- A fresh seed shows a small patch of earth, so you can see where you planted.
- There is a limit: 60 plants, 14 of them trees, and 14 hills or hollows. It keeps the clearing open and light to run.
- Planted things also grow while Glade is closed.
- Cats do not care for treats. Everyone else comes for them, and sleeping animals may wake up.
- Snowdrops: planted flowers turn white in winter instead of disappearing.
- Clicking or holding a desktop icon no longer reaches the forest. Before, it could throw the dog's stick.
- A save file that cannot be read is kept as `forest.old` and a new forest starts.

Not checked: the wheel with a real mouse, Windows 11, several screens.

Added later (2027-01-01), asked for by the user: a double-click on an empty spot hides and shows the desktop icons. Not while a tool is held, because quick clicks belong to the tool. Closing Glade brings the icons back, and the next start hides them again.

### Round 5: weather and soft balance (built 2027-01-01)

Answers (2027-01-01):

- **Kinds:** rain and snow, thunderstorms (soft flash, far behind the hills), fog and rainbows, windy days.
- **Pace:** calm. Mostly fair, showers of 10 to 30 minutes a few times a day, some days dry.
- **Balance:** gentle, over days. Dry days turn the grass yellow and shrink the pond. A lot of rain makes it spill over and leaves puddles. It always recovers by itself.
- **Your part:** the rain cloud waters, trees and bushes keep the ground green longer, and ponds you dig take up extra water.
- **Animals:** they shelter under trees and bushes in rain. Fewer come when it is very dry or flooded, and they return when the forest is well.
- **Menu:** own weather, or Clear, Rain, Storm, Fog or Windy until you go back to its own.
- **While closed:** the weather goes on, but a long break never leaves the forest dried out or flooded.
- **Looks:** rain A, soft grey, and mist 1, thin dots (`docs/sketches/weather.png`).

Decided while building:

- The weather follows from the date and time alone, so it also passes while Glade is closed, and nothing extra is saved for it. Some weeks are wetter than others.
- A rainbow also comes after the player's own rain cloud.
- A "long break" is more than a day and a half.
- Weather picked in the menu is mostly for the eye: it waters the ground five times more slowly than real showers. Like the time of day, the choice goes back to the forest's own after a restart.
- In winter nothing floods or dries out, and snow clouds make no lightning.

Not checked: drought and flood over real days (only with time sped up), Windows 11, several screens.

### Round 6: settings (built 2027-01-01)

Start with Windows was asked for earlier and is built (2027-01-01): a choice in the tree icon menu, off until you pick it.

Answers (2027-01-01):

- **Place:** a wooden board in the forest, opened with Settings in the tree icon menu. You see the forest change behind it.
- **Settings:** how lively it is (animals, weather changes), saving power (smooth, normal, saving, and resting on battery), seasons (calendar, southern half of the world, or a favourite season), mouse and icons (double-click, how long to hold for the wheel, animals ignore the mouse).
- **Remember:** everything, also the time of day and the weather from the menu.
- **Start over:** New forest asks once to be sure. The old forest is kept and one click brings it back.
- **Board look:** C, the signpost (`docs/sketches/settings.png`).

Decided while building:

- While the signpost is open, other windows and the icons make room. They come back when it closes. A click beside it closes it.
- On battery Glade saves power from the start. "Rest" means the picture stands still until the mouse moves over the desktop.
- "Often" brings about three times as many showers as "Normal", but each one waters the ground less, so the forest stays as well as before.
- Bringing the old forest back swaps the two, so nothing is ever lost.

Not checked: clicking the signpost with a real mouse, a laptop on battery, Windows 11, several screens.

### Round 7: optimization and first GitHub release (built 2027-01-01, published as 0.1.0)

Answers (2027-01-01):

- **Public:** only after the user has tried Glade with their own mouse and says it is good. Until then the project stays private.
- **Download:** one file that sets itself up. It asks once whether to copy itself to a fixed place, and it can remove itself again.
- **Lighter:** both, half and half: less work for the processor, and smoother while the mouse is on the desktop.
- **Front page:** a short moving picture first, still pictures below.

Decided while building:

- Drawing one picture takes a third to a half of the time it took before, and looks exactly the same. On the real desktop, on a clear summer day with the mouse away, Glade went from about 3.5% to about 2% of one processor core.
- With the mouse on the desktop it now aims for about 45 pictures a second, was 30.
- Sending only the changed part of the picture to the screen was tried. It was slower, so the whole picture is still sent.
- Glade moves in to `%LOCALAPPDATA%\Programs\Glade`, without administrator rights. It shows up in the Start menu and in the Windows list of apps. Removing it keeps the forest unless the user says otherwise.
- A newer `glade.exe` offers to replace the older one that lives there.
- The program needs no extra files from Microsoft, and a processor from about 2009 or later.
- The moving picture and the icon are made by the program's own code (`src/film.rs`), which is not part of the released file.

Not checked: the wheel, the signpost and the double-click with a real mouse, the smoother pace with a real mouse, a laptop on battery, a real restart, Windows 11, several screens, the Windows warning about unknown programs, and the questions shown when removing Glade by hand.

The user tried it and said it is good. The project is public and version 0.1.0 is published.

## Small additions after 0.1.0

- **See-through taskbar** (asked for and built on 2027-01-02, published as 0.1.1): a choice on the signpost, off at first. Only the background of the taskbar becomes transparent, everything else on it stays the same. Glade renews it about ten times a second, because Windows puts its own background back now and then.
- **Signpost on upright screens** (built on 2027-01-02, published as 0.1.2): it was too tall there. Now it has two pages with a "More signs" button. Wide screens are unchanged.

## Second update

### Round 8: sound (built 2027-01-02)

Answers (2027-01-02):

- **At first:** silent until the user turns it on. Glade remembers the choice.
- **Style:** soft and natural, good to have on for hours.
- **Covered:** the sound fades out when windows cover the whole desktop, and then uses nothing.
- **Sounds:** all four kinds: weather, time of day, the user's own actions, and the visiting animals.
- **Switch:** in the pine tree menu: Sound, with Off, Quiet, Normal and Loud. Not on the signpost.
- **Other sound:** when music, a video or a call plays, the forest fades out. It comes back softly some seconds after that ends.
- **Fullness:** calm, with quiet pauses. Soft wind, and a bird every now and then.
- **Source:** Glade makes every sound itself while it runs. No recordings.

Decided while building:

- Only sounds of other programs that last longer than about two seconds count, so a short message sound does not stop the forest. It comes back six seconds after the other sound ends.
- The sound also stops while Glade is paused, and while the computer is locked.
- Falling snow makes no sound, and in winter there are only a few thin bird notes.
- The thunder comes two to four seconds after the lightning.
- Rabbits and deer are silent.
- Sound costs less than 1% of one processor core while it plays, and nothing while it is off.

The user listened to every sound and said they are good.

Not checked: a headset or Bluetooth speakers, changing speakers while it plays, a real call, and a locked computer.

### Round 9: optimization and release (built 2027-01-02, published as 0.2.0)

Answers (2027-01-02):

- **Lighter:** windy and stormy days first. Everything should look the same.
- **Finding sound:** a small wooden sign, once: sound is in the pine tree menu.
- **New versions:** a line in the menu shows the version, and a click opens the download page in the browser. Glade itself never goes online.
- **Release:** version 0.2.0 is published after the user tried it and says it is good.

Decided while building:

- Measured again under equal conditions, wind and storms cost only a little more than a calm day. The 4% that the question mentioned probably came from the mouse being on the desktop. Mist was the most expensive weather, so it got most of the work.
- Ten comparison pictures look exactly the same before and after.
- The sign stays for two minutes, counted only while the forest can be seen. A click on it, or turning the sound on, takes it away. After ten seconds it counts as read and never comes back.

Not checked: the sign, the version line and the sound menu with a real mouse.

The user tried it and said it is good. Version 0.2.0 is published.

## Later ideas

- More than one screen
