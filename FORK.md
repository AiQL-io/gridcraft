# AiQL's fork of GridCraft

This is [GridCraft](https://github.com/storytold/gridcraft) 0.20.0 with changes made by AiQL for the spreadsheets of its
Platform. It is not the original: report problems with it here, not there. The licences are GridCraft's own (MIT or
Apache-2.0, see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`), for the changes too.

What is different:

- **Files managed by the page** (`?files=host`, `packaging/web/README.md`): inside a page that keeps the files, the
  editor offers no file or help-page commands of its own.
- **New charts in the theme's colours**: they start with chart style 2. With style 1, as in the original 0.20.0, they are
  drawn in greys. The original has changed this too since ([#5066](https://github.com/storytold/gridcraft/pull/5066)).
- **Text typed with a dash** (`- item`): an entry that starts with `-` or `+` and uses a name the workbook doesn't have
  stays text, where GridCraft, as Excel does, makes it a formula that shows `#NAME?`. With `=` it is still a formula.

Only the web editor is released here, by `.github/workflows/platform-release.yml`. The command line program is the
original's.
