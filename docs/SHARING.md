# Share a WindCraft tail vane

[**Open the draft page**](https://postmanpat-303.github.io/windcraft-plugin/share/) · [**Browse community vanes**](https://workshop.solidcraft.io/search?q=windcraft-vane&kind=model&sort=new) · [WindCraft on Workshop](https://workshop.solidcraft.io/plugin/mrgreen/windcraft)

**Autofill the Workshop form** The optional [WindCraft Workshop drafts browser extension](#optional-browser-helper) fills the **name, summary, formatted description and tags**. You can preview and edit all four fields. Prefer to copy them yourself? Use the [draft page](https://postmanpat-303.github.io/windcraft-plugin/share/).

For a clear listing, give your vane a short, distinctive name and show the whole silhouette in the first picture. Preview the print instructions and maker credit. Keep **windcraft-vane** in Tags so the community search can find your design. You attach the files, choose a licence and press **Publish model** yourself.

## Make your pack

In WindCraft, choose **My design → Mounting and fit → Tail**, pick a community vane or create your own, then build. Choose **Export plates → Parts → Workshop vane pack**. You can use the exported folder, the Save As ZIP or a pack from Studio.

### Pick how to fill the form

| | Where to start | What to do |
| --- | --- | --- |
| **Copy the fields** | [Open the draft page](https://postmanpat-303.github.io/windcraft-plugin/share/) | Drop in your ZIP or Workshop.txt, or paste a WV1 code. Choose **Open Workshop** and use each **Copy** button to fill the matching field. No installation needed. |
| **Fill all four together** | [Set up the optional browser helper](#optional-browser-helper), then open [Upload a model](https://workshop.solidcraft.io/publish) directly | Click **Share a WindCraft vane** above Name, drop the pack into the helper and review it. Press **Fill Workshop draft**. The four fields stay editable. |

![A Fart Tail example in the WindCraft draft page, with the printed vane, tags and description preview](../gallery/share-vane.png)

**Changed the outline by hand?** Select **Hand-drawn** and check the fitting. The mounting end is 2.8 mm thick and the two 2.9 × 4.9 mm slots are 17 mm apart, centre to centre. Use a new picture and a flat plate from your edited part. This mode omits the WV1 code because a preset cannot recreate new sketch geometry.

## Review and publish

1. Give the vane a distinctive name. The usual title is **WindCraft · Garden Breeze · Tail vane**. Add your public maker name, credit any source design and describe what you printed or tested.
2. Extract the ZIP if you used one. On Workshop, add your **.sc** under **SolidCraft design**, **.3mf** under **3D previews** and **.png** under **Pictures**. Keep Workshop.txt as your draft.
3. Pick a category such as **Hobby & toys**. Verify the model version, minimum SolidCraft version and licence. Check all credit requirements before confirming your rights. Use **Publish model** yourself when everything looks right.
4. Keep **windcraft-vane** in the Tags field. Once Workshop indexes a public model, the **Browse community vanes** link on the [main WindCraft page](https://workshop.solidcraft.io/plugin/mrgreen/windcraft) searches for matching models, newest first. Search results can appear without a plugin update. Built-in menu items are curated separately.

### Optional browser helper

[**Download the browser helper · 1.0.0 ZIP**](https://postmanpat-303.github.io/windcraft-plugin/share/WindCraft-Workshop-drafts-1.0.0.zip) · [Read the source](../tools/workshop-drafts) · [Checksums](https://postmanpat-303.github.io/windcraft-plugin/share/SHA256SUMS.txt)

This is a separate, unpacked browser extension. It is not a SolidCraft plugin or a browser-store release. The draft page works without it.

1. Review the source and extract the ZIP to a folder you can keep. The folder should contain **manifest.json**, **open.js**, **windcraft.js** and **LICENSE**.
2. On a desktop browser that permits unpacked extensions, follow the official [Edge](https://learn.microsoft.com/en-us/microsoft-edge/extensions/getting-started/extension-sideloading) or [Chrome](https://developer.chrome.com/docs/extensions/get-started/tutorial/hello-world#load-unpacked) instructions. Choose **Load unpacked** and select that folder. If your device is managed or you prefer to avoid developer mode, use the draft page.
3. Click the extension’s toolbar icon to open Workshop. Sign in if needed and choose **Upload a model**. If the button is missing after switching pages, open the [Publish page](https://workshop.solidcraft.io/publish) in a new tab.
4. Use **Review WindCraft draft → Undo fill** to restore the previous four fields while the draft is unchanged. If you have edited a field, the helper preserves it. Use the individual **Copy** controls to update just what you want.

The helper runs on the Workshop Publish page. It reads a selected pack locally, extracts the vane code and builds the text. It does not attach files, check rights, choose a licence or submit a post. The standalone page never puts your design in the URL. Only use text you intend to share on the Workshop form.

**Testing** covered the six sample packs, ZIPs from Studio and Save As, and a local simulation of the four observed Workshop fields in Edge. No test model was published. If Workshop changes its form, use the draft page and copy the text.

[Six editable examples](../examples/vanes) · [Assembly guide](../ASSEMBLY.md) · [Official Workshop publishing guide](https://workshop.solidcraft.io/docs/publishing.md)
