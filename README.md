# Paperside Apps

Apps for [Paperside](https://github.com/andreyantipov/paperside), the firmware for BOOX Picco. The iPhone app lists them
under Apps and brings them to Picco. They are released here, apart from the firmware.

| App                       | What it does                                                    |
| ------------------------- | --------------------------------------------------------------- |
| [Notes](apps/notes)       | Notes and lists, written on Picco. The iPhone keeps a copy      |
| [Calendar](apps/calendar) | A month, and what is planned for each day. Its icon shows today |

## An app

- An app is a crate in `apps` that implements `Program` of `paperside-sdk` and draws with the components of
  `paperside-ui`. Both come from the repository of Paperside, by the tag of a release.
- It is built to one `.wasm` file. `app.json` and `icon.txt` are in a section of that file, so nothing else belongs to it.
- It sees the files of its own folder and nothing else: no network, no books and no settings. With `"texts": true` the
  iPhone keeps a copy of its `.txt` files, to read them there and to bring them back to a new card.
- It looks like every other app: its name is in the status bar, `Window` has a title, one action and a menu. `Rows` are for
  a list, `Options` for a long touch. They come from `paperside-ui`, and so do the gestures.
- `System::ask` opens the keyboard of Picco, and `Input::Typed` says that `System::typed` has the text.

`app.json`:

| Field     | Meaning                                                                       |
| --------- | ----------------------------------------------------------------------------- |
| `id`      | Names its file and its folder: small letters, digits and hyphens              |
| `name`    | Under its icon, at most 12 letters                                            |
| `summary` | One sentence for the list on the iPhone                                       |
| `actions` | At most three words for its menu on the desktop, which start it with `Action` |
| `texts`   | Whether the iPhone keeps a copy of its texts                                  |
| `today`   | Whether its icon is the day of today, as on a calendar                        |

The version is the one in `Cargo.toml`.

`icon.txt` is 39 rows of 39 letters, in which `#` is black. It fills its plate: a black head from side to side, and below
it one sign. A test looks at that.

## Build

```sh
nix develop
pnpm install
pnpm run check
pnpm run build
```

`build` holds the apps and `registry.json`, which says what there is, with a SHA-256 of each file. Every change on `main`
puts them on the branch `registry`, where the iPhone app reads them.
