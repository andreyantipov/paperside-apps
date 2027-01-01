# Paperside Apps

Apps for [Paperside](https://github.com/andreyantipov/paperside), the firmware for BOOX Picco. The iPhone app lists them
under Apps and brings them to Picco. They are released here, apart from the firmware.

| App                 | What it does                                                         |
| ------------------- | -------------------------------------------------------------------- |
| [Notes](apps/notes) | Notes and lists from the iPhone, whose boxes can be checked on Picco |

## An app

- An app is a crate in `apps` that implements `Program` of `paperside-sdk` and draws with the components of
  `paperside-ui`. Both come from the repository of Paperside, by the tag of a release.
- It is built to one `.wasm` file. `app.json` and `icon.txt` are in a section of that file, so nothing else belongs to it.
- It sees the files of its own folder and nothing else: no network, no books and no settings. With `"texts": true` the
  iPhone shares its `.txt` files and keeps both sides the same.

`app.json`:

| Field     | Meaning                                                                       |
| --------- | ----------------------------------------------------------------------------- |
| `id`      | Names its file and its folder: small letters, digits and hyphens              |
| `name`    | Under its icon, at most 12 letters                                            |
| `summary` | One sentence for the list on the iPhone                                       |
| `actions` | At most three words for its menu on the desktop, which start it with `Action` |
| `texts`   | Whether the iPhone shares its texts                                           |

The version is the one in `Cargo.toml`.

## Build

```sh
nix develop
pnpm install
pnpm run check
pnpm run build
```

`build` holds the apps and `registry.json`, which says what there is, with a SHA-256 of each file. Every change on `main`
puts them on the branch `registry`, where the iPhone app reads them.
