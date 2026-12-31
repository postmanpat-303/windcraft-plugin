# Share a WindCraft tail vane

[**Open the draft page**](https://postmanpat-303.github.io/windcraft-plugin/share/) · [**Browse community vanes**](https://workshop.solidcraft.io/search?q=windcraft-vane&kind=model&sort=new) · [WindCraft on Workshop](https://workshop.solidcraft.io/plugin/mrgreen/windcraft)

## Autofill the Workshop form

Want to share your tail vane on SolidCraft Workshop? **WindCraft Workshop drafts** adds a button above **Name** on the **Upload a model** page. Give it your WindCraft ZIP or **Workshop.txt** and it writes a draft you can edit. You still attach the files, review your rights and decide when to publish.

## Optional browser helper

[**Try the example and see the steps**](https://postmanpat-303.github.io/windcraft-plugin/share/setup/) · [**Download Windows setup**](https://postmanpat-303.github.io/windcraft-plugin/share/setup/WindCraft-Workshop-Setup-1.1.0.exe) · [**Skip installation and copy the text**](https://postmanpat-303.github.io/windcraft-plugin/share/)

The helper fills **Name**, **Summary**, **Description** and **Tags** in Brave, Chrome or Edge. It works separately from the SolidCraft plugin. Try **Fill the example** on the illustrated guide to see an Acid Smiley post without signing in.

| 1 · Find the new button | 2 · Review the draft | 3 · Check the four fields |
| --- | --- | --- |
| [![Share a WindCraft vane above the model name](../gallery/drafts/1-open.png)](../gallery/drafts/1-open.png) | [![Preview with the editable information and Fill Workshop draft button](../gallery/drafts/2-review.png)](../gallery/drafts/2-review.png) | [![The four fields filled, with file attachments and rights left to you](../gallery/drafts/3-filled.png)](../gallery/drafts/3-filled.png) |
| Choose **Share a WindCraft vane**. | Load the pack, add credit and choose **Fill Workshop draft**. | Make your edits. **Undo fill** restores an untouched draft. |

*The pictures show the extension on an offline sample form. Select a picture to enlarge it.*

### Install once on Windows

Windows 10 or 11 · Version 1.1.0 · 149 KB · [Checksums](https://postmanpat-303.github.io/windcraft-plugin/share/setup/SHA256SUMS.txt) · [Setup source](../tools/workshop-drafts/setup)

The Windows setup file is unsigned. Use it only if you trust its source. If your device blocks installation or you prefer to keep Developer mode off, use the [draft page](https://postmanpat-303.github.io/windcraft-plugin/share/).

1. Run **WindCraft-Workshop-Setup-1.1.0.exe**. Choose your browser and select **Prepare folder**. Setup checks and unpacks four files into a permanent folder. Keep that folder in place.
2. Open the extensions address shown in setup. If you have version 1.0, save any draft and turn off the old copy before loading 1.1.0.
3. Turn on **Developer mode** and select **Load unpacked**. In setup choose **Copy folder path**. In the folder picker, press **Ctrl+L**, paste the path, press **Enter** and choose **Select Folder**.
4. Check for **WindCraft Workshop drafts 1.1.0** in Extensions. Open [Workshop Publish](https://workshop.solidcraft.io/publish) in a fresh tab, sign in and choose **Upload a model**.

[![Step three of Windows setup showing the folder picker for Brave](../gallery/drafts/4-setup.png)](https://postmanpat-303.github.io/windcraft-plugin/share/setup/#install)

<details>
<summary>Manual ZIP installation, troubleshooting and privacy</summary>

[Download the 1.1.0 ZIP](https://postmanpat-303.github.io/windcraft-plugin/share/WindCraft-Workshop-drafts-1.1.0.zip) · [Read the extension source](../tools/workshop-drafts) · [ZIP checksums](https://postmanpat-303.github.io/windcraft-plugin/share/SHA256SUMS.txt)

1. Review the source and extract the ZIP to a folder you can keep. The folder should contain **manifest.json**, **open.js**, **windcraft.js** and **LICENSE**.
2. On a desktop browser that permits unpacked extensions, follow the official [Edge](https://learn.microsoft.com/en-us/microsoft-edge/extensions/getting-started/extension-sideloading) or [Chrome](https://developer.chrome.com/docs/extensions/get-started/tutorial/hello-world#load-unpacked) instructions. Choose **Load unpacked** and select that folder. If your device is managed or you prefer to avoid developer mode, use the draft page.
3. Click the extension’s toolbar icon to open Workshop. Sign in if needed and choose **Upload a model**. If the button is missing after switching pages, open the [Publish page](https://workshop.solidcraft.io/publish) in a new tab.
4. Use **Review WindCraft draft → Undo fill** to restore the previous four fields while the draft is unchanged. If you have edited a field, the helper preserves it. Use the individual **Copy** controls to update just what you want.

The helper runs on the Workshop Publish page. It reads the small Workshop.txt in your selected pack locally. A WV1 code selects a preset. For a hand-drawn part it reads the name, piece count and vein setting, then asks you to check the mount. It does not attach files, check rights, choose a licence or submit a post. The standalone page never puts your design in the URL. Only use text you intend to share on the Workshop form.

If the form changes, you can still copy each field from the [draft page](https://postmanpat-303.github.io/windcraft-plugin/share/). To remove the helper, open Extensions and choose **Remove** on its card.

</details>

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

[Six editable examples](../examples/vanes) · [Assembly guide](../ASSEMBLY.md) · [Official Workshop publishing guide](https://workshop.solidcraft.io/docs/publishing.md)
