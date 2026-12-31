# Building and testing WindCraft 2.7.0

[Return to WindCraft](README.md)

## Release layout

Use the repository root as the working directory. The main release has one plugin ZIP, named `windcraft-2.7.0.zip`, so SolidCraft can resolve both Install from URL and updates. The build writes `WindCraft-2.7.0.zip`. Use the same bytes with the lowercase name on GitHub. Keep the optional exporter and the complete kit on the separate `kit-2.7.0` release. Only the main release is marked latest.

The Workshop manifest names the main ZIP and nineteen images. The cover and garden giant are AI illustrations. The second picture is the real garden test. Three loops group nine rotor previews without changing their frames or timing. The four assembly guides, community vanes and eight original credit cards keep their own slots. Keep the release ZIP and permissions fixed when refreshing the listing for an existing version.

## Rebuild

The verification machine used Rust 1.99.1, the wasm32-unknown-unknown target, wasm-tools 1.243.0, Python 3.12.10, SolidCraft CLI 0.78.0 and Node 24. Put cargo, wasm-tools and solidcraft-cli on PATH or set WASM_TOOLS for the component tool. Extract the source into a short, clean directory and run from the folder with Cargo.toml.

    python tools/build_air.py --verify

The command checks both components, runs the plugin tests in a private profile and compares the ZIPs with tools/windcraft-2.7.0.sha256. It does not install a live plugin. Keep work/air-art and windcraft/tiles to reproduce the artwork. Any new build needs its own review. The internal air entry name and the construction field preserve older editable designs.

    npm ci --prefix lab
    python tools/build_air.py --studio --verify
    cd lab
    node test-air.mjs --core-only
    node test-air.mjs --cpu
    node test-air.mjs

The browser tests use the installed Edge browser and intercept external requests. The resulting self-contained HTML can be opened locally. The Studio can save a design JSON, a U1 3MF or a ZIP of the printable parts.

## Wind by region and the browser setup guide

The hosted Studio, offline HTML and plugin use the same WC2 recipe format. To test its wind controls and build the web and offline editions, continue in **lab** with Node 24 and the Studio core built above.

    node test-blade-advice.mjs
    node test-wind-ui.mjs
    node test-wind-ui.mjs --cpu
    node test-slider-reset.mjs
    node test-colours.mjs
    node test-colours.mjs --cpu
    node test-regions.mjs
    node test-regions.mjs --cpu
    node package-studio.mjs
    cd ..

The two HTML copies under **dist/studio** and inside **WindCraft-Studio.zip** have identical bytes. Serve the contents of that folder under **studio/**. The [regional data and build notes](tools/wind-atlas/) explain the averages. A local Studio session uses the bundled data without connecting to a weather service.

The [Windows setup build and illustrated guide tests](tools/workshop-drafts/setup/) use the same published 1.1.0 browser extension. They are separate from the SolidCraft plugin build.

## Colour transfer

Custom WC2 designs add two six-digit RGB values to the palette token, front first. For example, `eclipse~39DAD3~7322B6` preserves the underlying Eclipse preset. A non-default pole size still comes last. Named WC2 and WC1 codes keep their previous format. WV1 shares only a vane.

Run the following checks after the Studio build. The cross-engine test compares colours, meshes, recipes and U1 filament assignments. The two extended rotor sweeps are included in the Rust run.

    cargo test --release --locked --lib -- --include-ignored
    cargo build --locked --release --bins
    python tests/colour_recipes.py
    python tests/colour_transfer.py --reviewed 14bfcba59fb7738f33dd880ee026a22b66933cc0d6782b7b94ba8485fed0dc70 --companion 9c5f3405096f4979d28e50d81cbb0369c66602c386cda56a771cc885703b9352

The last command checks and installs the two reviewed ZIPs in a disposable SolidCraft profile. It reads RGB values from saved .sc meshes and compares the two export paths. To use the actual value from Studio, run `node test-colours.mjs --show-code` inside lab. Save the single WC2 line to a text file and pass that path with `--clipboard`.

In a disposable drawing, paste the example from the README into **Load recipe**. Check the colours in the dialog and report. Save, reopen, change the tail, rebuild, and export through both commands. Check the two U1 slots and the workshop list. Switch **Use Studio colours** off and choose a named palette. A second export should carry only that palette.

## Community vanes

Generate the seven thumbnail tiles with the native catalogue tool if the vane shapes change. Rebuild and review both archives after changing any tiles. To test the released builds, use their exact hashes below. These tests run in a private profile.

    cargo build --locked --release --bins
    python tests/vane_finish.py --reviewed 14bfcba59fb7738f33dd880ee026a22b66933cc0d6782b7b94ba8485fed0dc70 --companion 9c5f3405096f4979d28e50d81cbb0369c66602c386cda56a771cc885703b9352
    python tests/vane_workshop.py --reviewed 14bfcba59fb7738f33dd880ee026a22b66933cc0d6782b7b94ba8485fed0dc70 --companion 9c5f3405096f4979d28e50d81cbb0369c66602c386cda56a771cc885703b9352 --output work/vane-packs
    cd lab
    node test-vanes.mjs --cpu
    node test-vanes.mjs
    cd ..

The test creates six packs, compares the ZIP and folder outputs, rebuilds the native sketches and tests all six slicer choices. The three community vanes use mrgreen’s original sketches. The export path writes only the selected vane, preview, flat plate and listing notes.

## Checking first saves in SolidCraft

The location tests below install into disposable profiles, including one without a saved display path. They check a first save, a corrected subfolder, remembered choices, missing permission and later approval, plus the full-path picker and both File export destinations. The [helper tests](tools/folder_picker/README.md) check the same locations from the two Windows tools.

For a desktop check, grant a new empty folder to `plates` in a clean SolidCraft profile. Leave the Windows folder tool closed. Create a 218 mm double Web with 12 front and 14 rear blades, a printed axle and 20 mm pole. Check that **Export plates** starts at **Approved folder** with a six-plate plan. Choose **Subfolder**, try a blank name and then `..`. Both should leave the folder empty. In the same dialog enter `Garden/Blue` and save. Expect project 0001 and a matching workshop sheet there. Reopen the command and check that the subfolder is still selected. Switch back to **Approved folder** and check for project 0002 in the root. Recheck **Browse** after confirming a full path in the folder manager.

## Share to community

Open a copy of a pole-mounted design in SolidCraft 0.78. Suppress the old tail and draw a replacement using the 2.8 mm two-key fitting. Test **Share to community** on the assembly and standalone vane. Confirm the preview, part and plate show the new outline. Change **Leaf veins** and repeat. Reopen the exported .sc and check the last feature can be suppressed. The original drawing should stay unchanged.

The optional [Workshop draft helper](tools/workshop-drafts/README.md) has its own local build and offline form tests. Run them with both hand-drawn and code-based examples.

## Assembly player and movies

The offline player uses actual parts from the 24.3 mm example. From the project root run npm ci --prefix lab, then use the following PowerShell commands. The packed meshes are supplied. Edge and FFmpeg are used for testing and rendering.

    $env:NODE_PATH=(Resolve-Path lab/node_modules).Path
    node film/build.cjs
    node film/test_ui.cjs
    $env:FFMPEG=(Get-Command ffmpeg.exe).Source
    node film/render.cjs plain keyed steel mount
    python film/audit.py $env:FFMPEG plain keyed steel mount
    python film/full.py $env:FFMPEG
    python film/short.py $env:FFMPEG
    node film/hero.cjs
    node film/tutorial-cards.cjs
    node film/credit-cards.cjs
    node film/workshop-loops.cjs
    node film/vane-cards.cjs

To rebuild the cutaways from scratch after building mill and installing the optional Python requirements, run the following first on Windows.

    python tests/axle_motion.py --out assembly
    python tests/insertion_check.py
    python tests/tail_check.py
    python film/models.py

To verify defaults and backward compatibility in a private SolidCraft profile, supply an original reviewed WindCraft 2.3 archive if you have one. This optional migration test is for maintainers with that historical archive.

    python tests/axle_defaults.py --reviewed 14bfcba59fb7738f33dd880ee026a22b66933cc0d6782b7b94ba8485fed0dc70 --legacy-archive <path-to-WindCraft-2.3.0.zip>

## Tests

From the repository root, install the optional Python test dependencies and run the suites.

    python -m pip install -r tests/requirements.txt
    cargo test --release --locked --lib -- --include-ignored
    cargo build --release --locked --bin mill --bin plates
    python -m unittest discover -s tests -p test_u1_validate.py
    python tests/mount/poles.py
    python tests/mount/air.py

Set WINDCRAFT_U1_MATRIX=1 for the expanded native export suite. tests/u1_desktop.py uses a private SolidCraft profile and requires a reviewed ZIP digest. The optional --designs folder accepts the original three saved design filenames.

    python tests/u1_desktop.py --reviewed 14bfcba59fb7738f33dd880ee026a22b66933cc0d6782b7b94ba8485fed0dc70
    python tests/u1_locations.py --reviewed 14bfcba59fb7738f33dd880ee026a22b66933cc0d6782b7b94ba8485fed0dc70 --companion 9c5f3405096f4979d28e50d81cbb0369c66602c386cda56a771cc885703b9352

    python tests/export_targets.py --reviewed 14bfcba59fb7738f33dd880ee026a22b66933cc0d6782b7b94ba8485fed0dc70 --companion 9c5f3405096f4979d28e50d81cbb0369c66602c386cda56a771cc885703b9352

To check portable files using separately installed slicers, run `python tests/slicer_imports.py <folder>`. For process tests, `tests/portable_slices.py` expects six 608 sunflower plates under each of bambu, orca and anycubic. The separate `tests/creality_slice.py <folder> --exe <CrealityPrint.exe>` checks the same example against Creality Print 7.3.3 and K1 PETG. The scripts use private profiles and save local test artifacts only.

The development plates binary reads one JSON object with settings and options on standard input and writes a 3MF to the first argument. Supply a second path for a text workshop sheet. A minimal input is {"settings":{"construction":"air","pole_mm":25.4},"options":{"scope":"all","brim":false,"stabilize":true}}.

## How the project fits together

- src/settings.rs preserves 20 mm WC2 codes. A nonstandard round pole appends the measured diameter. The range is 12 to 32 mm, with up to two decimals.
- src/mount builds the mast, cross-hole and matching key. docs/air-mount.md lists hardware and fitting dimensions.
- src/u1/slicers.json is the common catalogue. src/u1/portable.rs places geometry and writes 3MF Core. src/u1/output.rs prepares the same files for the ribbon and native File export.
- src/u1 writes the print-oriented component meshes, plate assignments, profile, preview and object selection bitmaps. The project includes model geometry and process settings without generated toolpaths.
- src/host/plates.rs validates the open document, generates numbered files and writes them into the granted folder. src/workshop.rs derives quantities and instructions from the recipe.
- src/destination.rs checks the selected path and computes a relative file name. The host enforces the write grant on every file.
- src/plate_state.rs is shared with the native exporter in src/save_as.rs. On build the designer publishes the WC2 settings and feature identifiers in org.windcraft.plates. The exporter only inspects the open design, then returns an in-memory archive. Personal folder paths stay out of the design.
- tests/u1_validate.py checks effective settings, positions, brims, recipes and mesh equivalence. A digital check cannot establish fit, strength, wear, first-layer adhesion or how much wind a physical rotor needs.
