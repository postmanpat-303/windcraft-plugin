# Share a WindCraft tail vane

[**Open the draft page**](https://postmanpat-303.github.io/windcraft-plugin/share/) · [**Browse community vanes**](https://workshop.solidcraft.io/search?q=windcraft-vane&kind=model&sort=new) · [WindCraft on Workshop](https://workshop.solidcraft.io/plugin/mrgreen/windcraft)

## Autofill the Workshop form

The optional [WindCraft Workshop drafts browser extension](#optional-browser-helper) fills the **name, summary, formatted description and tags**. You can preview and edit all four fields. Prefer to copy them yourself? Use the [draft page](https://postmanpat-303.github.io/windcraft-plugin/share/).

For a clear listing, give your vane a short, distinctive name and show the whole silhouette in the first picture. Preview the print instructions and maker credit. Keep **windcraft-vane** in Tags so the community search can find your design. You attach the files, choose a licence and press **Publish model** yourself.

## Make your pack

In WindCraft, choose **My design → Mounting and fit → Tail**, pick **Community vanes** or **Create your own**, then build. Turn on **Leaf veins** before building if you want a raised pattern. It follows the available space around text and cutouts. A WV1 code shares the base outline. The full WC2 recipe also remembers the switch.

In 2.6 choose **Model → Share to community**, enter an optional public vane name, check the destination and press **Prepare files**. For another location choose **File → Export → Additional Formats → WindCraft plates → Share to community** with the matching Save As plugin. In 2.5 use **Export plates → Parts → Workshop vane pack** for preset designs. You can also use a pack from Studio.

The pack stays on your computer. Review the editable **.sc**, printable **.3mf**, picture and **Workshop.txt**. Keep your original .sc for its curves and construction history.

## Hand-drawn vanes

1. Save your design. Leave the replacement vane and its details visible. Hide or suppress the old tail. For a standalone vane, hide any unrelated bodies. Keep the work in the main component and finish the sketch.
2. Keep the original mounting tongue and both slots. Centre the flat 2.8 mm body on the YZ plane. Separate solid badges may touch the faces at X = ±1.4 mm. Keep up to four flat badges fully over material and clear of the keys.
3. Choose **Model → Share to community** for an editable outline copy. Or use **Export plates** and select **Tail vane only** or **Complete kit**. Complete kits need the original windmill parts. Unrelated edits and unsupported geometry may require a separate SolidCraft export.
4. For a hand-drawn part, choose **Leaf veins** in the export form. The switch affects the copy. If the drawing already has a joined **WindCraft / Leaf veins** feature, suppress that last feature to remove it. The raised pattern prints in the vane colour, three extra layers at 0.20 mm. The mounting tab stays flat. If there is too little space for a pattern, leave the switch off.
5. Use **Model → Export plates** to copy body colours. Save As in SolidCraft 0.78 asks for colours separately. Print each loose badge flat and dry-fit it against the model before bonding. Check the first layer, fit and free movement. A U1 kit can use tools 3 and 4 for the vane and accent, with the mast and yoke sharing tool 2.

If a later edit affects the rotors or hardware, keep the full editable file. WindCraft will stop when it cannot verify a matching print. Save a separate copy of the visible vane and use **Tail vane only** for a spare.

### Pick how to fill the form

| | Where to start | What to do |
| --- | --- | --- |
| **Copy the fields** | [Open the draft page](https://postmanpat-303.github.io/windcraft-plugin/share/) | Drop in your ZIP or Workshop.txt, or paste a WV1 code. Choose **Open Workshop** and use each **Copy** button to fill the matching field. No installation needed. |
| **Fill all four together** | [Set up the optional browser helper](#optional-browser-helper), then open [Upload a model](https://workshop.solidcraft.io/publish) directly | Click **Share a WindCraft vane** above Name, drop the pack into the helper and review it. Press **Fill Workshop draft**. The four fields stay editable. |

![The extension preview with Fart Tail, leaf veins, tags and the Fill Workshop draft button](../gallery/share-vane.png)

**Changed the outline by hand?** Draft helper 1.1 reads the vane name, piece count and vein setting from the new Workshop.txt or ZIP. Check the fitting yourself. The mounting end is 2.8 mm thick and the two 2.9 × 4.9 mm slots are 17 mm apart, centre to centre. With an earlier helper, select **Hand-drawn** and enter the details yourself. Leave out WV1 codes that no longer describe the shape.

## Review and publish

1. Give the vane a distinctive name. The usual title is **WindCraft · Garden Breeze · Tail vane**. Add your public maker name, credit any source design and describe what you printed or tested.
2. Extract the ZIP if you used one. On Workshop, add your **.sc** under **SolidCraft design**, **.3mf** under **3D previews** and **.png** under **Pictures**. Keep Workshop.txt as your draft.
3. Pick a category such as **Hobby & toys**. Verify the model version, minimum SolidCraft version and licence. Check all credit requirements before confirming your rights. Use **Publish model** yourself when everything looks right.
4. Keep **windcraft-vane** in the Tags field. Once Workshop indexes a public model, the **Browse community vanes** link on the [main WindCraft page](https://workshop.solidcraft.io/plugin/mrgreen/windcraft) searches for matching models, newest first. Search results can appear without a plugin update. Built-in menu items are curated separately.

### Optional browser helper

[**Download the browser helper · 1.1.0 ZIP**](https://postmanpat-303.github.io/windcraft-plugin/share/WindCraft-Workshop-drafts-1.1.0.zip) · [Read the source](../tools/workshop-drafts) · [Checksums](https://postmanpat-303.github.io/windcraft-plugin/share/SHA256SUMS.txt)

The helper is an optional desktop browser extension. It works separately from the SolidCraft plugin. You can use the [draft page](https://postmanpat-303.github.io/windcraft-plugin/share/) without changing your browser.

**Already using 1.0?** For automatic detection of hand-drawn packs and leaf veins, review the new files, replace the four files in your existing extension folder and choose **Reload** in your browser’s extensions manager. Refresh the Workshop Publish tab after saving any draft text. You can keep using the old version with presets.

1. Review the source and extract the ZIP to a folder you can keep. The folder should contain **manifest.json**, **open.js**, **windcraft.js** and **LICENSE**.
2. On a desktop browser that permits unpacked extensions, follow the official [Edge](https://learn.microsoft.com/en-us/microsoft-edge/extensions/getting-started/extension-sideloading) or [Chrome](https://developer.chrome.com/docs/extensions/get-started/tutorial/hello-world#load-unpacked) instructions. Choose **Load unpacked** and select that folder. If your device is managed or you prefer to avoid developer mode, use the draft page.
3. Click the extension’s toolbar icon to open Workshop. Sign in if needed and choose **Upload a model**. If the button is missing after switching pages, open the [Publish page](https://workshop.solidcraft.io/publish) in a new tab.
4. Use **Review WindCraft draft → Undo fill** to restore the previous four fields while the draft is unchanged. If you have edited a field, the helper preserves it. Use the individual **Copy** controls to update just what you want.

The helper runs on the Workshop Publish page. It reads the small Workshop.txt in your selected pack locally. A WV1 code selects a preset. For a hand-drawn part it reads the name, piece count and vein setting, then asks you to check the mount. It does not attach files, check rights, choose a licence or submit a post. The standalone page never puts your design in the URL. Only use text you intend to share on the Workshop form.

**Testing** covered the six sample packs, flat and raised custom vanes, ZIPs from Studio and Save As, and a local simulation of the four observed Workshop fields in Edge. No test model was published. If Workshop changes its form, use the draft page and copy the text.

[Six editable examples](../examples/vanes) · [Assembly guide](../ASSEMBLY.md) · [Official Workshop publishing guide](https://workshop.solidcraft.io/docs/publishing.md)
