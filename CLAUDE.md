# Glade

A living pixel-art forest clearing that replaces the desktop picture on Windows. It sits behind the icons and windows, and the user plays with it: part playful visitor (everything reacts to the mouse), part little god (rain, seeds, animals, digging).

Written in Rust. It will be released on GitHub under the MIT licence.

- The plan, the rounds and every answer so far: `docs/PLAN.md`. Read it before each round.
- Style sketches: `docs/sketches/styles.html`. The chosen one is D, pixel art.

## Rules for the world

- **Light first.** It runs all day behind other work. It stops drawing when nothing of it can be seen.
- **Never get in the way.** Icons, windows and the normal right-click menu keep working. Closing Glade brings the old desktop picture back.
- **Private.** No internet and no tracking.
- **Soft nature.** Nothing visibly dies, and the forest always recovers.

## Style

- Pixel art: big square pixels, hard edges, no blur, no smooth scaling, no half-see-through pixels.
- Every colour comes from a short dark-to-light list in `src/art.rs`. Use dots (dithering) to blend, not new colours.
- Light comes from the upper right. Shadows are one flat darker patch on the ground.

## Checks

Run the independent ones side by side, and keep each script to about a minute.

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- `cargo run --release -- --snapshot out.bmp date=2027-01-20 hour=22` draws one picture without touching the desktop. Look at a few dates and hours.
- `cargo test --release film -- --ignored` makes the moving picture for the README and the icon again.
- `cargo test --release sounds_to_hear -- --ignored` writes every sound and a page to listen to them in `target/sounds`.
- For changes to the desktop part: run it for real (`glade --here`, without the question about moving in), look at it behind the icons, measure processor and memory use, then run `glade --quit` and check that the old desktop picture is back.

## How a round runs

Every round goes like this:

1. **Questions first.** Always, even when the plan already covers the round. See below.
2. **Save the answers** in the plan doc under that round, with the date.
3. **Build it.**
4. **Check it** (see "Checks").
5. **Commit**, mark the round as done in the plan doc, and note what changed from the plan and why.
6. **Report** in short, plain words, and offer the next round's questions.

Small bug fixes and direct requests need no questions. Just do them.

The last round of every big update is an optimization round, and the release comes at its end.

## Questions (Q&A)

- Use the question window (AskUserQuestion): up to 4 questions in one go, more sets if the round has more open choices.
- 2 to 4 concrete options each. The recommended one comes first and is marked "(Recommended)".
- Each option says what the player would see or feel, not how it is coded.
- Each question must make sense on its own. Say how it works now if that matters.
- Ask only what is really open. Look in the plan doc and the code first, and don't ask again what was already answered.
- If an answer combines options or is the user's own idea, follow it as written.
- For how something looks, sketch 2 or 3 versions and let the user choose.

## How to write to the user

- Plain, short sentences. No code words unless they ask.
- Say what was checked and what was not. Other computers, Windows 11 and several screens are not checked here. Sounds can be measured but not heard: the user judges them.
- One short line of progress during long work.
- An approval question stands alone at the end of the message.