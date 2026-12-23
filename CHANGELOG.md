# Changelog

All notable changes to Tessera are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Tests

- Million-node synthetic stress run on Windows x64: 1,000,000 empty files in
  1,000 folders (1,001,001 nodes). `tessera-cli` scanned it in 3.44s and
  scanned plus JSON/CSV/HTML exports in 31.59s, with 0 permission errors and
  `cancelled=false`. JSON 90,102,526 B, CSV 93,000,078 B (1,000,000 rows),
  HTML 3,568 B. This is a single cold scan of an all-empty-file synthetic tree,
  not a general benchmark; the published 400k files / 146s / 162 MB baseline
  is unchanged. Slow-disk and four-view filtering remain untested.

## [0.4.5] - 2026-12-23

### Added

- External-action handoff kit for the two remaining blocked tasks: `docs/handoff.md`
  gives step-by-step Web UI instructions for the Wiki first page, social preview
  upload and installer signing/notarization secrets. `scripts/check_external_gates.py`
  verifies all three gates in one read-only command, and `scripts/sync_wiki.py`
  pushes the versioned `docs/wiki/` pages once the first page exists. a WiX v3 definition (`packaging/wix/main.wxs`) with
  `scripts/build_msi.py` (Windows x64 MSI, stable component GUIDs and upgrade
  code, Start Menu shortcut, optional `signtool` signing), `scripts/build_deb.py`
  (Linux x64 DEB, pure-Python `ar` writer so local and CI output match) and
  `scripts/build_dmg.sh` (macOS arm64 DMG, app bundle, `iconutil` icon, optional
  `codesign` and `notarytool` notarization). Signing and notarization activate
  only when the matching GitHub Secrets are present, so unsigned artifacts are
  produced explicitly rather than silently. Documented in `docs/installer.md`.
- Two bilingual long-form pages on the showcase: `/guide/` covers disk-space
  triage (reading treemap area, finding large files four ways, filter syntax,
  export formats, known limits, FAQ) and `/cli/` documents every `scan` option,
  exit code and cron recipe. Both ship breadcrumb, how-to/article and FAQ
  structured data and share `site/assets/pages.css`.
- `scripts/site_seo_audit.py` with `scripts/site_seo_checks.py`: a read-only,
  standard-library audit of every page plus sitemap, robots and `llms.txt`, with
  baseline comparison, a `site seo/geo` CI job, `docs/site-seo-geo.md`, and
  before/after reports (`docs/site-seo-before.json`, `docs/site-seo-baseline.json`).
- Reduced-motion support (WCAG 2.3.3): `src/ui/motion.rs` reads the OS
  preference (Windows `SPI_GETCLIENTAREAANIMATION`, macOS `reduceMotion`, Unix
  env vars and GNOME `enable-animations`), overridable with
  `TESSERA_REDUCE_MOTION=1|0`. When active, egui animation time is zeroed, the
  scan spinner becomes a static dot and the progress bar stops animating.

### Changed

- GitHub Actions workflow hardening: upgraded `softprops/action-gh-release` to
  v3; added `timeout-minutes` to the release `dist`, `installer` and `publish`
  jobs; set `persist-credentials: false` on every checkout. Removed the stray
  `APPLE_NOTARY_PROFILE` secret from the DMG step (the build script already
  falls back to the registered `tessera-notary` profile, and a wrong value would
  break notarization). The CI `check` job now also verifies the MSI by
  administrative extraction on Windows, mirroring the DEB check on Linux.
  `actionlint` reports no findings. Version stays `0.4.4`.
- Task board cleanup: the two blocked items' status fields now hold a concise
  current state with links to the full evidence in `docs/tasks-done.md`, instead
  of duplicating the investigation log. Bare paths were converted to Markdown
  links. A follow-up check ruled out the last browser path (system Chrome
  profile has an expired GitHub session), so all three external gates remain
  blocked. Version stays `0.4.4`.
- Task board re-evaluation: the remaining GitHub SEO/GEO wrap-up drops from P2
  to P3, since product/build/release surfaces are complete and what remains is
  a one-time admin Web UI step (Wiki first page, social preview upload) plus a
  long-term external-signal goal. Installer signing/notarization stays P2 and
  still waits on repository Secrets (verified empty). All findings are recorded
  in `docs/tasks.md` and `docs/tasks-done.md`. Version stays `0.4.4`.
- Two dependency patches land without touching the manifest constraints:
  `sysinfo` 0.40.4 → 0.40.5 (fixes the build on older macOS versions) and
  `serde_json` 1.0.154 → 1.0.157. `Cargo.lock` is the only changed file.
- The GUI framework moves from eframe/egui 0.37 to 0.38. Only the screenshot
  helper needed adapting: `ColorImage` exposes `resolution()` instead of a
  `size` field and keeps its pixels private behind `as_raw()`. `Id::unique`
  still hashes its source with fixed seeds and `accesskit` is still an eframe
  default feature, so widget ids and accessibility wiring are unchanged.
- The release workflow gained an `installer` matrix job that builds MSI, DEB and
  DMG next to the portable archives and attaches them to the same GitHub
  Release; a failing installer no longer blocks the portable-archive release.
  It can also be triggered manually to validate packaging without cutting a
  tag. The CI matrix now rebuilds the MSI and DEB from the release artifacts on
  every push, so packaging regressions surface in pull requests.
- Social preview assets now carry the current 0.4.4 version label in both
  `docs/social-preview.png` and `site/assets/social-preview.png`, and the DEB
  `Maintainer` field uses the real maintainer address instead of a placeholder.
- The headless CLI handles Ctrl-C / SIGTERM gracefully: it flips an interrupt
  flag, calls `Scanner::cancel()` and finishes through the existing cancelled
  export path, so partial text/JSON/CSV/HTML reports and snapshots are written
  instead of losing the scan. Added the `ctrlc` dependency.
- Settings and snapshot writes use a backup/rollback replace sequence: a failed
  rename no longer deletes the old file first, and a failed second attempt
  rolls the backup back. Snapshot serialization now runs on a background
  thread, polled each frame, so finishing a large scan does not stall the UI.
- The GUI keeps two versions: a preview refresh version for cheap treemap
  layout and a tree content version for expensive whole-tree derived caches.
  Sidebar totals, detail rows and filter weights are recomputed on real
  content changes rather than every 260 ms preview tick.
- `TagSet.tags` is private with read-only accessors, and the details panel
  disambiguates "reveal in tree" from "select in file manager" via a typed
  action enum. Toolbar geometry uses named constants. JSON export writes the
  tree with an explicit stack, so deeply nested paths cannot overflow the
  call stack.
- Task board hygiene: completed code-review items were archived with their
  full fields and exit conditions; the two remaining externally blocked
  items were re-evaluated and timestamped, and older progress logs moved
  out of `docs/tasks.md` into `docs/tasks-done.md`. A follow-up check
  exhausted Wiki/social-preview automation paths and kept both blocked.

- Showcase crawl surfaces: `robots.txt` explicitly allows ten AI crawlers and
  declares the sitemap; `sitemap.xml` lists only canonical URLs with full
  hreflang alternates; `404.html` is `noindex,follow` with its own description
  and links back into the site; `llms.txt` gains a per-page map, direct answers
  and citation guidance.
- Home page head and structure: `og:image:type`, `twitter:image:alt`, an
  `llms.txt` alternate link, a skip link, `h4`-under-`h2` heading jumps fixed to
  `h3`, and navigation/footer links to the two new pages.
- Scanner policy constants (split threshold, split depth, thread cap, fallback
  parallelism) are named and moved to `src/scanner/consts.rs`; the snapshot
  category mapping now reuses the model's canonical `category_index` instead of
  keeping a second match in the cache codec.
- Repository governance docs (`CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`,
  `SECURITY.md`) moved from the repo root into `.github/`; README, English
  README, Wiki source and the repository SEO audit path checks follow the new
  location. No behavior change.

### Fixed

- CI Windows `check` no longer cancels at the 45-minute job timeout: the
  `Verify MSI installer` step used `msiexec /a ... /qb` with a relative MSI
  path, so on the non-interactive hosted runner the basic-UI/error dialog hung
  indefinitely. It now passes an absolute path, uses `/qn /norestart` with a
  verbose log, has its own 10-minute step timeout and prints the log tail on
  failure. The unpack checks also had a second long-hidden bug: they looked in
  `TARGETDIR` root, while the WiX `INSTALLFOLDER` extracts to
  `TARGETDIR\Tessera\`; they now check that directory and compare each file's
  SHA256 with the built artifact. Both fixes were reproduced locally with the
  same WiX v3.14 toolchain. `docs/installer.md` §6 documents the layout.
- Live scan progress no longer counts the scan root twice; the folder count now
  matches the final summary.
- The details content list keeps zero-byte files and empty folders visible when
  no filter is active; an active filter still hides them.
- A single file used as the scan root now gets a full-canvas treemap tile, and
  the details panel explains that it is a file instead of an empty folder.
- JSON exports keep the `tree` root as an object when `--min-size` is larger
  than the root; only descendants are trimmed, while top-level totals remain
  the full scan summary.
- CLI help now states that `--csv-limit 0` means all files and that
  `--one-file-system` is a no-op on Windows.
- Directory aggregation, filtered totals, HTML report counts, scanner error
  counts and depth arithmetic now use saturating operations consistently; the
  snapshot pre-allocation bound accounts for the actual root path length, and
  snapshot saving rejects trees above `u32::MAX` nodes instead of truncating the
  count. Tag bitmasks ignore extra slots beyond `MAX_TAGS`, and ancestor/path
  walks cap out on a malformed tree instead of looping forever.
- Escape now closes the Settings, tag-editor and export dialogs in addition to
  the picker and help; when an active filter hides every child, the treemap
  shows a “no matches — clear the filter” note instead of a blank canvas. The
  empty-state action row no longer requests a negative spacing on very narrow
  windows. Export write-failure wording is shared across JSON, CSV and HTML so
  the three reports cannot drift apart.
- `finalize` and the live preview aggregate over shared child references
  instead of cloning each directory's child list, removing one temporary
  `Vec<NodeId>` allocation per directory per aggregation pass.
- Bottom-up aggregation (`Tree::finalize`), filtered-size computation and tag
  hit propagation now visit each node at most once, so a malformed tree with a
  child cycle terminates instead of growing the traversal stack without bound.
  Added a `finalize_terminates_on_a_malformed_cycle` regression test.
- The GUI and `tessera-cli` entry points parse arguments as `OsString`, so a
  non-UTF-8 path no longer panics before the parser can report an error. Values
  are kept as `OsString` until a typed option actually needs text.
- Snapshot saving no longer holds an immutable borrow of the current tree while
  joining a previous writer; a pending background writer is awaited before a
  new one starts instead of being detached, so write errors are never silently
  dropped and two threads cannot race on the same snapshot path.
- Review pass (2026-12-23): `parse_size` rejects non-finite or out-of-range
  `--min-size` values instead of saturating to `u64::MAX`; a CLI option used as
  another option's value (for example `--json --csv`) is reported as a missing
  value rather than creating a file named `--csv`.
- Snapshot loading rejects node names that are not a single path component
  (including NUL), closing a path-escape route when a restored tree becomes a
  report or file-manager path. Snapshot writing now caps nodes at the same
  `MAX_NODES` as loading and reports parent ids that do not fit `i32`. Live
  progress counts a directory whose `read_dir` failed so the live folder total
  matches the final summary; preview trees carry the real `cancelled` flag
  instead of pretending to be complete.
- GUI state: `handle_keys` no longer triggers F5 / Ctrl+O / Ctrl+1..4 while a
  text field is focused; dropped files take the first entry without allocating
  a `Vec`; same-root preview refreshes that actually append nodes now bump
  `tree_version`, so filter weights, sidebar totals and detail rows stop
  reading stale first-frame data; failed preview/scan results clear stale tag
  hits, the tag dirty flag and the top-files cache. Filter and frame-cache
  lookups no longer clone `filter_text` on a cache hit.
- GUI layout: directory size text aligns with the header top instead of
  overlapping child tiles; the compact toolbar threshold matches the drawer
  collapse width after subtracting row margins; quad-pane rectangles are
  clipped to the available area so a short window cannot draw outside it.
  A cross-module `expect` in the pane renderer became a guarded early return,
  and non-Windows/non-Unix font candidates now have a compilable empty impl.

### Changed

- Showcase content is corrected without changing any published version, file
  size or SHA value: the stale `egui 0.37` reference and the "no Ctrl-C"
  claim are gone, the compression/sparse/dedup FAQ now says disk usage may be
  overstated, the download wording matches the three portable archives that
  actually ship, and the 13 ms figure is labelled as a debug-build measurement.
- Navigation/theme/language controls on all three pages use kebab-case semantic
  ids, and the language and theme toggles carry correct, localised ARIA labels
  and `aria-checked` state. The audit tooling's inline CSS/JS is split into
  separate `site/assets` modules so each code file stays within 200 lines; the
  self-contained, build-free static deployment and SEO contract are unchanged.
- Python audit/version scripts are split into `scripts/seo/` and
  `scripts/versioning/` modules behind the original thin entry points; all
  public commands behave identically and the managed version surfaces remain
  a single source of truth. `src/model/tree.rs` is split so its query helpers
  live in `src/model/tree/lookup.rs`, keeping every source file ≤200 lines.
- Version bumped to `0.4.5` (patch) across `VERSION` and its 13 managed
  surfaces. The `project-standard current release status` surface now accepts
  either "已发布" or "待发布" wording, so the version checker no longer forces
  the docs to claim an unreleased tag exists; `docs/versioning.md` records the
  contract. Tag `v0.4.5` has not been created and no Release was published.
- All 17 Rust files over the 200-line limit were split into focused
  submodules (158 `.rs` files, none above 200 lines), covering the GUI
  toolbar/status/preview/settings/theme/fonts/panes/bars, the app state and
  navigation layers, and the CLI and cache test modules. Public interfaces and
  existing test names are unchanged.
- egui widget ids are semantic kebab-case names instead of positional indices:
  view-layout buttons, settings tabs, sidebar tag removal, treemap panes,
  volume popup controls and three scroll containers. `Id::unique` remains a
  stable hash, so dialog and popup ids were deliberately left alone.

### Docs

- Task-board SSOT pass: archived the completed code-hardening and source-split
  work into `docs/tasks-done.md`, re-evaluated the two remaining externally
  blocked items (installer signing P2, repository SEO/GEO P3) with fresh gate
  evidence, and refreshed both documents' status fields to 2026-12-15 21:42.
  No completion was claimed for items that still require administrator Web UI
  actions or signing Secrets. Version stays `0.4.4`.
- 2026-12-23 review documentation pass: `docs/architecture.md`,
  `docs/functional-spec.md` (FR-12 snapshot rules), `README.md` known limits,
  `docs/project-memory.md`, `docs/tasks.md`, `docs/tasks-done.md` and
  `docs/README.md` synced with the 0.4.5 split, the snapshot hardening, the
  new semantic ids and the local MSVC/Windows-SDK link environment recipe.
- `docs/a11y-acceptance.md`: accessibility acceptance record separating
  machine-verifiable evidence (accesskit feature, 72 semantic egui ids,
  keyboard-input suppression tests, reduced-motion, bilingual copy) from the
  manual screen-reader / keyboard walkthrough still required by NFR-06 and
  the headless-GUI limitation of this machine. No completion is claimed for
  the manual acceptance.

## [0.4.4] - 2026-12-08

### Added

- Repository SEO/GEO layer: descriptive repository slug and 20 topics, a
  structured Chinese/English README with FAQ and project facts, `CITATION.cff`,
  root and site `llms.txt`, a versioned Wiki source pack, richer release notes,
  canonical/JSON-LD site metadata, an XML sitemap, a documented policy and a
  reproducible audit script with baseline comparison.
- Brand identity: a three-tile “T” mark (blue, teal, amber on ink), horizontal
  wordmarks for light/dark backgrounds, a brand board, SVG/PNG marks and a
  multi-size Windows icon. The app now sets a real window/taskbar icon and shows
  a matching 20 px badge in the toolbar on wide windows; double-clicking the
  badge scans the next volume.
- Brand documentation at `docs/brand.md`, plus the new mark in README (both
  languages), the project site header, favicon and Apple touch icon.
- Pure-Rust `build.rs` that wraps `assets/brand/tessera.ico` into
  `RT_GROUP_ICON`/`RT_ICON` resources and converts them with MSVC's `cvtres`,
  so Windows executables get an Explorer icon without `rc.exe`.
- Top-left volume switch chip: clicking it opens a list of mounted volumes
  (with free space), and double-clicking it — or the Tessera name — scans the
  next volume directly. The active volume is matched case-insensitively, with
  longest-prefix handling for nested Unix mounts.
- A larger Settings button in the top-right toolbar, replacing the 11 px status
  bar link. The settings window now has General / Scanning / Interface / About
  tabs, vertical scrolling and an 82×26 close button.
- Real settings for showing the disk-volume sidebar, showing the details panel,
  and the default zoom depth (1–9). Depth changes apply to current views and
  every new scan; scan options still apply from the next scan.
- About tab with version, tagline, project description, GitHub and Releases
  links, MIT license, settings/snapshot paths and a shortcut summary.
- Settings keys `show_sidebar`, `show_details` and `default_depth`; ADS moved
  from the toolbar into the Scanning tab.
- Project showcase language toggle: `tessera.appti.cn` now switches between
  Chinese and English from the header, covering visible copy, page title,
  description, Open Graph metadata, image alt text, captions and aria labels.
  The choice persists in `localStorage` (`tessera-lang`), can be forced with
  `?lang=en` / `?lang=zh`, and otherwise follows the browser language.
- Single-source release versioning: the repository-root `VERSION` file is now
  the only editable version value. Cargo manifests, release links, the project
  showcase, site notes and current specification baselines derive from it;
  historical changelog entries and archived tasks stay untouched. A checked-in
  version tool provides sync and check operations, CI gains a dedicated
  `version consistency` job, the release workflow refuses tags that do not
  match `VERSION`, and release archives now include the `VERSION` file. The
  policy is documented in `docs/versioning.md`.

### Fixed

- `one-file-system` now checks the scan root's direct children too, so a mount
  directly below the root can no longer be traversed.
- Starting a new scan no longer cancels the previous one until the new worker
  has actually started; a failed start keeps the old scan reachable and leaves
  the path field untouched.
- Snapshot saves with a bare filename no longer fail trying to create an empty
  parent directory.
- Hand-edited tag files now go through the same delimiter/length checks as
  in-app edits instead of bypassing validation.
- The recent-scan list is genuinely newest-first, matching its documentation.
- Details, frame cache, panes and treemap layout now tolerate stale or
  out-of-range node IDs instead of indexing them directly; filtered weights
  also reflect the current filter in the same frame.
- Squarified layout keeps its row sum/max/min incrementally instead of cloning
  and rescanning the row for every candidate, removing the quadratic path on
  very wide folders.

### Changed

- The toolbar's export drop-down now lives in its own module, and every Rust
  source file stays at or below 200 lines. New stable IDs cover the brand mark,
  volume chip, Settings/Help buttons, scan-overlay Stop, empty-state actions and
  Settings controls, so localized labels no longer change widget identity.
- Release profile now uses fat LTO, one codegen unit, `panic = "abort"` and
  symbol stripping; the GUI build no longer compiles `sysinfo`'s component, GPU,
  network, system and user collectors. Locally this cut `tessera.exe` from
  7,528,448 to 5,898,240 bytes (−21.7%) and `tessera-cli.exe` from 515,584 to
  423,936 bytes (−17.8%).
- Toolbar simplified: Scan and Stop share one primary button, JSON / CSV /
  HTML moved into a single Export ▼ menu, and the redundant "Views" label was
  removed. The narrower action group gives the path field more room at every
  window width.
- Volume sidebar rows are compact: every entry now shows drive plus volume
  label, marks the active volume, replaces the tall progress bar with a thin
  capacity line and shows only free space (full usage is in the tooltip).
- The status bar no longer reports the internal tile count; it keeps the scan
  summary, version, language/theme toggles and read-error count.
- The showcase header collapses its download CTA to the icon below 420 px, and
  filter-note monospace tokens stay inline instead of becoming separate blocks,
  so the new language button fits at 390 px without wrapping the header.

## [0.4.3] - 2026-12-02

### Added

- Standalone static project showcase at `site/` (single-file HTML, inline CSS
  and JS, self-contained screenshots, lightbox, responsive layout). Vercel
  deploys it as a static site; Rust sources are excluded from the upload.
- Showcase light/dark theme switch: the header toggle persists the choice in
  `localStorage` (`tessera-theme`), otherwise follows
  `prefers-color-scheme`; ARIA state and `theme-color` stay in sync. App
  screenshots, code blocks, the download panel, footer, lightbox and toast
  remain dark islands in light mode.
- Live scan preview: selecting a volume or path immediately builds a
  depth-limited treemap (3 directory / 4 file levels, 12k nodes) from the
  shared scanner arena and refreshes it every 260 ms, folding deeper bytes into
  visible ancestors. The complete tree replaces the preview when the scan ends.
- Settings dialog and `settings.txt` persistence: language, theme, ADS,
  skip-hidden, scanner threads and restore-on-launch. The status bar adds a
  one-click 中文 / English toggle, and the whole GUI (toolbar, sidebars, dialogs,
  help, exports and status messages) is localised.
- `tessera-cli` console binary. Release `tessera.exe` now uses the
  Windows GUI subsystem (`Subsystem 2`), so launching the GUI no longer opens a
  console window; the CLI keeps the console subsystem for scripts and SSH.

### Fixed

- Vercel deployment no longer runs `cargo build` in an environment whose rustc
  1.92 cannot satisfy the project's 1.95 MSRV (and which lacks Linux GUI
  libraries). `vercel.json` pins `framework: null`, a no-op build command and
  `outputDirectory: site`; `.vercelignore` keeps `Cargo.toml`/`target/` out of
  the build input.
- Filter keywords are consistently case-insensitive: `NAME:`, `TYPE:`, `EXT:`
  and `DIR`/`FILE` all work in any case, and the original value after `name:`
  is preserved for display.
- Showcase theme toggle exposes a stable `role="switch"` / `aria-checked`
  state, and the 320px hero buttons stack instead of wrapping.

### Changed

- Project naming is now Tessera throughout: crate/library, both binaries, the
  platform config directory, font environment variables, docs and the showcase
  use `Tessera` / `tessera`, and snapshot magic is `TSC1`.
- CI Clippy now covers `--all-features` (including the development-only
  `screenshot` feature), and a headless `cargo check --no-default-features
  --all-targets` step verifies both binaries without GUI dependencies.

### Docs

- Added a project documentation set: `docs/architecture.md` (module
  boundaries, data flow, formats, invariants), `docs/functional-spec.md`
  (requirements, CLI contract, acceptance), `docs/project-standard.md`
  (SSOT, tasks, quality gates, release and security rules) and
  `docs/feasibility.md` (feasibility verdict, measured baseline, risks and
  gates), plus `docs/README.md` as the index.
- README (Chinese and English) now indexes the documentation, uses current
  module paths, localises the Chinese UI labels it quotes, and records the
  measured 408k-file/146s/162MB baseline plus the real limitations: logical
  versus allocated size, hard links, non-UTF-8 names, export-filter scope,
  fixed CLI/HTML languages, CLI Ctrl-C/BrokenPipe and CJK font fallback.
- Clarified that NTFS alternate-data-stream enumeration is best-effort: an
  unreadable stream is treated as zero streams and never aborts the scan.

### Security

- Settings, tags and snapshots now use `persist::write_atomic` (same-directory
  temp file, flush, rename; Windows retries after removing the old file). A
  failed save keeps the previous file and surfaces the error instead of leaving
  a truncated config or silently succeeding.
- Tag add/delete is transactional: the new `tags.txt` is persisted first, then
  the in-memory set is replaced. Tag names and rules reject `|` and line
  breaks so the line format cannot be corrupted. Failed deletes keep the tag.
- Root paths that are symlinks are rejected at `Scanner::start` and rechecked
  inside the worker, closing the start-to-worker TOCTOU window.
- Snapshot loading validates root uniqueness and parent links: root must be
  node 0 with no parent, every other node must have a parent, and parents must
  be directories. This rejects structurally impossible caches before layout.
- CSV formula-injection escaping now skips leading whitespace and tabs, so
  values such as `"  =cmd"` and `"\t@cmd"` are still prefixed with `'`.

### Fixed

- Scan error accounting is complete: `read_dir`, entry, file-type and metadata
  failures now increment node error counts as well as the global counter; depth
  arithmetic saturates instead of overflowing.
- Starting a scan no longer clears the current tree or drops the session cache
  before `Scanner::start` succeeds. A failed start keeps the user's view and
  shows the error.
- A cancelled scan that only reached the root is treated as a valid partial tree
  and labelled “stopped early”; unusable results clear the tree and preview
  state instead of leaving a stale treemap.
- When the scan thread ends without a result, the live-preview path clears the
  preview tree, resets progress and reports an error instead of waiting forever
  in preview mode.
- Preview refreshes and complete-tree installs remap focus, history, selection
  and hover by path instead of by stale index; filter text, filter object and
  depth survive a same-root rescan.
- Navigation is bounds-checked: `go_back` returns without a tree, invalid focus
  or history entries fall back to the root, and reveal/up/file-manager actions
  ignore out-of-range node or view indices.
- Snapshot saving returns `io::Result`; cancelled and preview trees are never
  written, and a write failure is appended to the scan-complete message.
- `parse_size` no longer lets an empty numeric part fall through to a valid
  zero; `json_string` documentation now matches its always-escaped behaviour.
- CLI stdout/stderr helpers tolerate `BrokenPipe` and flush explicitly, so
  piping a report into `head` no longer panics.

### Performance

- The treemap partitions children by weight with `select_nth_unstable_by`
  before squarifying and keeps only the largest 6,000 rectangles. A single
  directory with millions of children no longer allocates millions of rects;
  omitted nodes and bytes are still reported.
- HTML and SVG export apply the rectangle budget before building or laying out
  top-level and nested children.
- Filter keyword matching compares ASCII case-insensitively over byte windows,
  removing two temporary lowercase strings per visited node.
- Tree aggregation, category totals, ADS stream/byte counters and export byte
  totals use saturating arithmetic, so hostile or corrupt sizes cannot overflow.

### Changed

- Split oversized modules without changing behaviour: `src/persist.rs`,
  `src/cache/write.rs`, `src/tags/store.rs` and `src/app/scan/apply.rs`. Every
  Rust source file is now at most 200 lines.
- Removed the unused public `scanner::count_entries` API and its re-export.
- Added stable semantic IDs across the GUI: main windows, toolbar scan/stop/
  open/ADS/export/layout actions, breadcrumbs, filter controls, status-bar
  theme/language/settings, sidebar volumes/cache/tags, details actions and
  dialog rows. Deprecated `egui::Id::new` uses were replaced with `Id::unique`.
- The showcase now uses the Tessera brand instead of the old SpaceHound name,
  labels `0.4.1` as the latest release while stating the source is `0.4.3`,
  describes the repository as public, and adds IDs to nav, GitHub, release,
  source-build, SHA and lightbox controls.

### Tests

- Added cache regression tests for non-zero roots, a root with a parent, a file
  used as a parent, and a valid single-root snapshot.
- Extended CSV injection tests with leading-space and leading-tab formulas.
- Added a treemap regression test proving an 8,000-child directory keeps at
  most the 6,000-rectangle budget and reports the omitted 2,000 children.
- Re-ran formatting, strict Clippy, all-target tests and the release build
  before committing.

### Docs

- Updated the project standard, functional spec, architecture and feasibility
  documents to the `0.4.3` baseline: public repository with automatic hosted
  CI, atomic writes, root/snapshot validation, rectangle budgets, tolerant
  BrokenPipe and the remaining Ctrl-C limitation.
- Registered this audit on the task board and archived it with the commit and
  verification results.

## [0.4.2] - 2026-12-01

### Fixed

- Directory navigation on large scans is now much faster. The sidebar's
  file-category totals are cached by scan `generation` instead of walking the
  whole tree every frame; the details panel caches each folder's sorted child
  list by `(generation, focus, filter)` while colours still update instantly
  when tags or the theme change; and the treemap no longer sorts child nodes
  twice because `squarify` already sorts them by weight.

## [0.4.1] - 2026-11-30

### Fixed

- `type:` filters mixing known and unknown categories (e.g. `type:video,xyz`)
  no longer duplicate the token in the status bar's `unrecognized:` note.
- The scan overlay's progress bar no longer shows a misleading constant 0%
  percentage; it stays an animated indeterminate bar because the scanner
  cannot know the total up front.
- The scanner no longer clones every directory's child list just to drop it,
  removing one avoidable allocation per directory on large trees.
- Stable IDs added to the scan overlay's progress bar and percentage labels.

### Released

- Tag `v0.4.1` → `d5232b2`; CI run 46340800163 green on Ubuntu / macOS /
  Windows plus the Rust 1.95 MSRV job. Windows x64 portable zip attached to
  [the GitHub release](https://github.com/sutchan/tessera/releases/tag/v0.4.1).

## [0.4.0] - 2026-11-30

### Added

- Stable semantic IDs for the scan path, per-view filters, export/tag/picker
  inputs, each split pane and the HTML report sections, so UI automation and
  bug reports can address exact widgets.
- MSRV CI job (`cargo check --all-targets` on Rust 1.95) and SHA256 checksum
  files next to every release archive.

### Changed

- Split every Rust source file over 200 lines into focused modules:
  `model`, `scanner`, `cache`, `filter`, `tags`, `treemap`, `cli`, `export`,
  `ui::dialogs`, `ui::panes` and `ui::treemap_view`.
- Declared MSRV is now 1.95 (matching `eframe 0.37` / `sysinfo 0.40`); the
  release workflow builds the matrix target and packages its artifacts.
- Version bumped to 0.4.0. No standalone `/prototype` directory exists in the
  repository; the audit used README, `docs/tasks.md` and the preview/report
  screenshots as the visual and behaviour baseline.

### Fixed

- JSON export no longer emits a trailing comma for file nodes; output parses
  with strict JSON readers.
- `dir`/`folder` filters keep real folder weight instead of collapsing to zero.
- Treemaps no longer truncate folders to 120 children; every weighted child is
  laid out, and undrawn nodes are reported with their size.
- Empty directories are accepted as valid scans; cancelled scans no longer
  overwrite the previous snapshot.
- Snapshot loading rejects impossible node counts, caps names at 64 KiB and
  caps pre-allocation; saves are atomic via a temporary file and rename.
- A panicking scan worker reports failure instead of leaving the UI stuck
  forever; poisoned locks are recovered.
- Filtered details use filtered sizes consistently and show `200 of N`.
- Folder picker filters directories before the 2,500-entry cap and says when
  the list is truncated.
- CSV export escapes spreadsheet formulas; HTML counts and ADS figures follow
  the filtered view; non-UTF-8 names are skipped with an error instead of
  producing unreachable paths.
- `--top 0`, `Top-level entries`, unknown filter tokens and default export
  locations behave predictably.

## [0.3.0] - 2026-11-29

### Added

- HTML report export: one self-contained page with an inline SVG treemap,
  category legend and the largest files table. Available as `--html` and from
  the GUI toolbar; when a view has an active filter the report follows it.
- NTFS alternate data streams: `--streams` (and an `ADS` toggle in the GUI)
  counts named streams per file via `FindFirstStreamW`/`FindNextStreamW`, sums
  their bytes and shows them in the summary, details, JSON, CSV, HTML and
  terminal report. Stream bytes stay separate from the file size so treemap
  areas remain truthful.
- Scan cache: finished scans are kept in memory (four most recent) and can be
  reopened from the sidebar without touching the disk. The last scan is also
  written to a compact binary snapshot (`cache::default_path`, `--snapshot`)
  that `Restore last scan` loads on the next launch, clearly labelled as a
  snapshot.
- File-manager integration: `Reveal` selects the focused item in Explorer /
  Finder (xdg-open's parent on Linux) and `Open folder` opens its container.
- Layout cache: tile geometry is recomputed only when focus, filter, depth,
  area or generation changes; hover and selection repaint cached tiles.
- Regression test that lays out a 50k-node synthetic tree and asserts the tile
  budget and a generous time bound; measured ~13 ms in a debug build.

### Changed

- `treemap_view` was split into `layout` and `paint`; folder decorations
  (tag strips, error dots) are painted after children in reverse order.
- JSON summaries and nodes expose `ads_streams` / `ads_bytes`; CSV appends the
  same columns; the HTML report gains an ADS note when streams were counted.
- `tags::config_path` now builds on a shared `config_dir`.
- Version bumped to 0.3.0.

### Known limitations

- Snapshots can be stale: directory timestamps cannot prove file contents are
  unchanged, so per-directory incremental rescan is deliberately not
  implemented; Rescan is always available.
- Installers (MSI/DMG/DEB) require signing certificates and per-platform
  packaging toolchains, so 0.3.0 ships as an archive.

## [0.2.0] - 2026-11-29

### Added

- Colour tags: up to eight rules (same syntax as the filter box), each with a
  colour; matching files are painted, folders get a bottom strip when tagged
  content lives inside, details list the tags. Rules persist to `tags.txt` in
  the platform config folder, with sensible starter tags.
- Multiple views: one scan can be shown in 1, 2 or 4 treemap panes, each with
  its own zoom position, filter, depth and selection. Toolbar buttons and
  `Ctrl+1` / `Ctrl+2` / `Ctrl+4` switch layouts; clicking a pane makes it active.
- `--views N` opens the GUI with a split layout, useful for screenshots and
  multi-monitor setups.
- Tag editor dialog with colour swatches; tags can be added and removed from
  the sidebar.

### Changed

- Breadcrumbs and the filter/depth bar now follow the active view.
- The details pane shows tag chips for the focused folder.
- The default README is Simplified Chinese; the English version moved to
  `docs/README.en.md`, with cross-links in both directions.

### Known limitations

- NTFS alternate data streams, scan caching and HTML report export are still
  unimplemented; see `docs/tasks.md`.

## [0.1.0] - 2026-11-29

### Added

- Parallel disk scanner with cancellation, live progress, permission-error
  counting and symlink loop protection.
- Squarified treemap layout with zoomable navigation, breadcrumbs and double
  click drill-down.
- Filters: size bounds, extension, category, name substring, file/folder kind,
  plus quoted phrases; treemap areas stay honest to filtered bytes.
- Exports: streamed JSON tree, CSV of the largest files, and a terminal report.
- GUI: volumes sidebar, details pane, largest-files list, dark/light themes,
  CJK font fallback, drag-and-drop folders, in-app export dialog.
- CLI: `tessera scan` for headless use over SSH with `--json`, `--csv`,
  `--top`, `--min-size`, `--depth`, `--csv-limit`, `--threads`,
  `--one-file-system`, `--skip-hidden`.
- Optional `screenshot` feature to capture the window for documentation.
- GitHub Actions CI matrix for Linux, macOS and Windows (fmt, clippy, tests,
  release build).

### Fixed

- Strict size filters (`>1kb`) no longer match the boundary value.
- `tessera --shot FILE PATH` parsed the screenshot path as a scan path.
