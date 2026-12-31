# WindCraft Workshop drafts setup

[Try the sample and follow the illustrated steps](https://postmanpat-303.github.io/windcraft-plugin/share/setup/) · [Maker guide](../../../docs/SHARING.md#optional-browser-helper)

The unsigned Windows wizard packages the published WindCraft Workshop drafts 1.1.0 ZIP. **Prepare folder** verifies the bundled archive and its four files and creates a per-user folder under **%LOCALAPPDATA%\WindCraft\Workshop drafts\1.1.0**. An identical folder can be reused. A conflicting folder or a link stops preparation. The user approves the extension in Brave, Chrome or Edge with **Load unpacked**.

The wizard requires no admin privileges and leaves browser profiles, extension settings and policies alone. It never fetches code. Buttons can copy an address or path and open Workshop at the user's request. To remove the extension, choose **Remove** on its browser card. Once no browser uses the versioned folder, the user can delete that folder.

## Build and test

Use Windows with the .NET Framework, Visual Studio Build Tools with Roslyn, Node.js, Python 3 and Edge. From the repository root in PowerShell, run

```powershell
npm ci --prefix lab --no-audit --fund=false
$env:NODE_PATH = (Resolve-Path lab/node_modules).Path
node tools/workshop-drafts/build.cjs
python tools/workshop-drafts/setup/build.py --test
node tools/workshop-drafts/setup/guide.mjs
node tools/workshop-drafts/setup/tests/guide.mjs
```

- The build checks the published archive digest and exact entry list, generates the icon, compiles the installer and writes **dist/setup/SHA256SUMS.txt**. Line endings affect the ZIP digest. Check out the repository with LF endings. A compiler change can also affect the EXE hash.
- The tests exercise preparation in temporary directories, verify repeat use and conflicting files, and capture all four screens in three browser variants at five display scales. The test double handles clipboard and browser actions.
- The guide builder uses those screens and the three sample images in **gallery/drafts**. **dist/guide/local** is the offline set. Keep its files together. **dist/guide/web** belongs under **share/setup/** beside the published draft page and ZIP in **share/**.
- The guide test runs a file copy and a loopback web copy in disposable browser contexts. It checks the sample, Undo, browser selection, narrow screens and the download bytes. Set **WC_TEST_BRAVE** to a Brave executable to repeat the checks there.

## Make the three Workshop examples again

The fixture uses the actual extension on a local example form. It substitutes that form for Workshop and blocks other requests. No account or real Workshop upload is involved. From the repository root with the dependencies above, run

```powershell
node tools/workshop-drafts/setup/demo/capture.cjs tools/workshop-drafts/out/WindCraft-Workshop-drafts-1.1.0.zip dist/example-images
```

Review the screenshots before updating **gallery/drafts**. Rebuild the guide after any screenshot change.
