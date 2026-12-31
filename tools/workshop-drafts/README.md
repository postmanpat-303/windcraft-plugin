# WindCraft Workshop drafts

[Guide for makers](../../docs/SHARING.md) · [Open the draft page](https://postmanpat-303.github.io/windcraft-plugin/share/)

[Try the sample and view the illustrated Windows guide](https://postmanpat-303.github.io/windcraft-plugin/share/setup/) · [Build and test the setup wizard](setup/)

The static draft page and the optional Manifest V3 extension use the same generator. The browser content script is limited to the Workshop Publish page. The toolbar action opens that page in a new tab. No service credentials, external scripts, tracking or file uploads are used.

## Build from the repository root

Use the WindCraft Studio dependencies pinned in lab/package-lock.json. With Node and npm installed, run the following in PowerShell.

```powershell
npm ci --prefix lab --no-audit --fund=false
$env:NODE_PATH = (Resolve-Path lab/node_modules).Path
node tools/workshop-drafts/build.cjs
node tools/workshop-drafts/test-data.mjs
node tools/workshop-drafts/test-ui.cjs
node tools/workshop-drafts/test-ui.cjs --extension
```

The build produces a standalone HTML file, an unpacked extension folder and its ZIP in **out**. It embeds the existing WindCraft tiles. The ZIP reader uses the pinned fflate dependency. Both licences are in the generated scripts.

The browser tests use Edge in an isolated offline profile. A local fixture intercepts the form URL. The tests cover text generation, template codes, manual sketches, invalid inputs, responsive layouts, undo and draft protection. The extension test loads only in that temporary profile. No sign-in or live post is required.

## Boundaries

- **draft.js** accepts WV1 codes for the three original vanes and the three templates. A hand-drawn shape has no generated code.
- **pack.js** accepts a single small vane pack, checks the ZIP directory limits and extracts only Workshop.txt in memory. It never writes archive paths to disk.
- **workshop.js** writes only Name, Summary, Description and Tags. It checks every field before changing any, refuses to replace other text and offers undo while values match.
- **panel.js** runs the preview and field-copy controls. **open.js** opens the standard Publish page. The standalone page needs no extension.
- **fixture.html** represents the visible upload controls for the offline tests. It is excluded from the extension and the public draft page.

MIT · [WindCraft licence](../../LICENSE)
