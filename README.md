# WindCraft

Design a printable windmill with one rotor or two layers that turn in opposite directions. Preview the motion in WindCraft Studio, build the assembly in SolidCraft or go straight to the slicer.

**[Open in SolidCraft Workshop](https://workshop.solidcraft.io/plugin/mrgreen/windcraft)** · **[Download the plugin · v2.5.1](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/windcraft-2.5.1.zip)** · [Standalone Studio](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/WindCraft-Studio.html) · [Complete kit with animated guide](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.5.1/WindCraft-Complete-Kit-2.5.1.zip) · [All 15 designs](gallery/README.md) · [Interactive assembly player](https://postmanpat-303.github.io/windcraft-plugin/) · [Assembly guide](ASSEMBLY.md)

[![WindCraft with a golden double sunflower, a turquoise loop spinner and a berry rose](gallery/windcraft.png)](gallery/README.md)

*AI-generated cover illustration. The animations below use WindCraft’s 3D geometry.*

## Start without a bolt

The **double sunflower** has a 12-petal front rotor and a 14-petal rear rotor. Watch the gaps between them as they pass. The travelling pattern appears even though each flower turns at a steady speed.

| Sun garden | Loop dance | Tidal rings |
| --- | --- | --- |
| ![Double sunflower](gallery/sun-garden.webp) | ![Open-loop pair](gallery/loop-dance.webp) | ![Ripple pair](gallery/tidal-rings.webp) |
| Printed axle by default | Open, curved blades | Moving bands of colour |

Choose from nine blade patterns and eight palettes. Set 5–20 blades per rotor, a 120–240 mm diameter and a 12–32 mm round pole. You can also use a stake, post clamp or no mount.

## Swap the tail vane

![Acid Smiley, Shamrock and Fart Tail by mrgreen with a custom WIND shield](gallery/community-vanes.png)

Choose a mount, then open **My design → Mounting and fit → Tail**. Pick **Community vanes** for **Acid Smiley**, **Shamrock** or **Fart Tail** by mrgreen. Choose **Paste a vane code** to try **WV1-SHIELD-CORAL-WIND** on your own rotors. **Create your own** lets you add up to four letters or digits to a round badge, shield or pennant.

**Try Fart Tail** in WindCraft 2.5.1. The yellow puff has three curled openings. Choose it from the list or paste **WV1-FART**. [Get its editable sketch and flat 3MF](https://github.com/postmanpat-303/windcraft-plugin/tree/main/examples/vanes/WV1-FART).

Already have a windmill? Choose **Export plates → Parts → Tail vane only** and reuse both keys. To share, save a **Workshop vane pack**. It includes an editable SolidCraft part, a flat 3MF, a picture and suggested listing text. You decide what to publish.

[**Browse community vanes on Workshop**](https://workshop.solidcraft.io/search?q=windcraft-vane&kind=model&sort=new) · Newest models first

**Sharing a tail?** Name your model **WindCraft · Your design · Tail vane**. Add the tags **windcraft-vane**, **windcraft**, **tail-vane** and **windmill**. Link back to WindCraft and include your code if it still recreates the part. The search shows matching public models once Workshop indexes them. The plugin’s built-in examples are a separate selection.

### Autofill the Workshop form

Use the optional [**WindCraft Workshop drafts browser extension**](docs/SHARING.md#optional-browser-helper) to fill the **name, summary, formatted description and tags** together. In **Upload a model**, choose **Share a WindCraft vane**, load the ZIP or **Workshop.txt**, preview your post and select **Fill Workshop draft**. Choose **Hand-drawn** for custom artwork.

You attach the files, review rights and publish. You can also [prepare a draft and copy each field](https://postmanpat-303.github.io/windcraft-plugin/share/) without installing anything.

[**Get the six examples and sharing instructions**](https://github.com/postmanpat-303/windcraft-plugin/tree/main/examples/vanes)

## Studio or the SolidCraft plugin?

| I want to… | Best place to start |
| --- | --- |
| Watch the two layers spin, change their relative speeds or try an optical effect | [Standalone Studio](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/WindCraft-Studio.html) in a browser |
| Print on a Snapmaker U1 | Either tool. Studio can save a complete 3MF directly. |
| Keep editing the settings without CAD | **Save design** in Studio. Open the JSON file in Studio to continue. |
| Check fit against a part I designed, or reopen a `.sc` assembly | [SolidCraft plugin](https://workshop.solidcraft.io/plugin/mrgreen/windcraft). The recipe and individual mesh parts travel with the CAD document. |
| Choose Bambu Lab, Creality, Anycubic, OrcaSlicer or Other | **Model → Export plates** in SolidCraft. Choose your actual printer, material and colours in the slicer. |

**For a quick print**, download [Studio](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/WindCraft-Studio.html) and open the HTML file in a browser. It works offline without SolidCraft. Check your pole size, choose **Save Snapmaker U1 3MF** and open the file as a project in Snapmaker Orca. For individual meshes and plates, use **Separate STLs & plates**. The optional **Buy me a coffee** link opens a separate website only when you select it.

**To move a design into SolidCraft**, select **Copy code** in Studio. In **Model → WindCraft**, set **Start with** to **Load recipe**, paste into **Recipe** and choose **Build or update**.

### Fitting the windmill to a custom bracket

Model your bracket first. Build the windmill and check the clearance against the bracket. In a test with a bracket blank, changing the pole from 20 to 28.4 mm rebuilt the 15 windmill parts, kept the original bracket and exported six WindCraft plates. Export a custom bracket separately.

Keep the generated mesh parts together, unchanged and last in the timeline while you adjust the WindCraft settings. If you change those parts or add later features, WindCraft blocks updates and plate export to protect your work. Copy the recipe from **WindCraft report** and use **Load recipe** in a fresh design to regenerate the windmill on its own.

## Install the SolidCraft plugin

1. With SolidCraft 0.78 or later, select **Open in SolidCraft** on the [Workshop page](https://workshop.solidcraft.io/plugin/mrgreen/windcraft). You can also use **Preferences → Plugins → Install from URL** and paste `postmanpat-303/windcraft-plugin`. Alternatively, download the [WindCraft plugin ZIP](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/windcraft-2.5.1.zip) and select **Install plugin**. Leave the ZIP intact.
2. Grant `plates` write access to a dedicated folder you can find easily, such as **Documents → WindCraft plates**. SolidCraft stores that choice. With this permission, your first quick save works immediately.
3. For a one-off destination, install the [optional Save As companion](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.5.1/WindCraft-Save-As-2.5.1.zip) using **Install plugin**. It adds **File → Export → Additional Formats → Export WindCraft plates**. Choose a folder or ZIP there.
4. Open **Model → WindCraft**. Try **Starter pair → Sun garden**. For a custom design, choose **My design**, enter the pole size and select **Build or update**.
5. In **Model → Export plates**, choose your slicer and select **Save plates**. Keep **Save workshop list** selected for a matching hardware list. Try **Fit samples only** before the full kit.

### Where do my plates go?

**Approved folder** means the folder you chose during installation. SolidCraft keeps its full path private from the plugin. Choose **Subfolder** and type `Garden/Blue` to create two nested folders there. If a name is blank or invalid, correct it and select **Save plates** again. Failed saves do not use a project number. WindCraft remembers the last successful destination.

**Saving to a different drive?** The **Browse** button in **Export plates** can only select the approved folder or a folder inside it. If SolidCraft reports “file path has no applicable folder grant”, browse back to that folder or cancel and reopen **Export plates**. For a one-off save elsewhere, use **File → Export → Additional Formats → WindCraft plates**, then pick **Folder** or **ZIP** with the Save As companion.

**Changed a tail by hand?** Export plates builds the saved WindCraft recipe. If you have suppressed parts or added features, keep your edited file. In a separate design, load the code from **WindCraft report**, choose the matching vane and rebuild. For a unique sketch, export the edited part separately.

On Windows, **Change WindCraft folder.exe** in the [complete kit](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.5.1/WindCraft-Complete-Kit-2.5.1.zip) shows the current path. Choose **Open** to see your files, or **Use this folder** to confirm a default. Reopen **Export plates** to see the full path and **Browse**. Existing setups with a confirmed path keep that view. Keep the matching ZIPs and Windows tools together.

If SolidCraft reports **permission denied**, open **Preferences → Plugins → Install plugin**, review the same ZIP, choose a dedicated folder for `plates` and grant write access. Reopen **Export plates**. You can also use the optional File exporter to choose a one-off destination.

## Try it offline

Extract the [complete kit](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.5.1/WindCraft-Complete-Kit-2.5.1.zip) and open **Start here.html**. Play the 15-design slideshow, copy a recipe or watch the close-ups. The printed axle is the default. No 608 bearings or steel bolt are needed for that version.

## Choose an assembly tutorial

**[Open the interactive assembly player](https://postmanpat-303.github.io/windcraft-plugin/)** · Choose your hardware below. Press **Play** or **Pause**, slow the motion to ¼ speed or turn on **Pause after each step**. **Replay step** shows one operation again. Drag the model to look behind a part.

| Build | Extra hardware for the double sunflower | MP4 | Snapmaker U1 |
| --- | --- | --- | --- |
| **[A · All printed · No bearings](https://postmanpat-303.github.io/windcraft-plugin/#plain)** | Round pole only. Plain hubs, shaft, sleeves and key are printed. | [1:03](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/printed-axle.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/printed-axle-u1.3mf) |
| **[B · Printed shaft + two 608 bearings](https://postmanpat-303.github.io/windcraft-plugin/#keyed)** | Round pole and two sealed 608 bearings. Trial for gentle, supervised airflow. | [1:09](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/printed-608-shaft.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/printed-608-shaft-u1.3mf) |
| **[C · M8 × 100 mm steel bolt + two 608 bearings](https://postmanpat-303.github.io/windcraft-plugin/#steel)** | Round pole, two sealed 608 bearings, M8 × 100 mm partly threaded bolt, washer and locknut. | [1:07](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/steel-bolt.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/steel-bolt-u1.3mf) |

All three examples use a **24.3 mm round pole**. A new plugin design starts with a **20 mm** pole. Measure the outside diameter and set your own size before building the mount.

[Watch the full assembly · 2:01](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.5.1/full-assembly.mp4) · [D · Tail and pole for every build](https://postmanpat-303.github.io/windcraft-plugin/#mount) · [Hardware checklist](examples/hardware.pdf) · [Editable examples and print times](ASSEMBLY.md)

## Print settings

**Snapmaker U1** creates one multicolour project for Snapmaker Orca. Open it as a project at 100% scale and check the four PETG slots. The examples use a 0.4 mm nozzle and 0.20 mm layers. Keep the webs flat. Face the bearing pockets up on 608 hubs.

**Bambu Lab, Creality, Anycubic, OrcaSlicer and Other** export one 3MF per plate. Open each plate separately, keep the parts together and choose your own machine, material and colours. Check bed exclusions and purge areas in your slicer.

Supports and rotor brims start **off**. If the petal tips lift, try a 2 mm outer brim. Tall fittings use separate 4–6 mm brims in the U1 project. Inspect the layer preview before printing.

The supplied U1 examples and fit tests were checked in the slicer. Their toolpaths used no support material. Physical fit, outdoor durability and wind loads still need testing. Stop if anything binds, rocks or rubs.

## Access and updates

The main plugin builds mesh parts from editable settings, reads the open design and stores WindCraft preferences. Quick saves use a write-only folder that you choose. The companion returns files through SolidCraft’s export dialog. Neither plugin has network access or starts a print.

When plugin update checks are enabled, SolidCraft checks this repository for new WindCraft releases. The optional exporter and the Windows tools are distributed separately. Match them to your main plugin version. The supplied Windows helpers target SolidCraft 0.78.0.

## Project

[Inspiration and credits](CREDITS.md) · [Third-party notices](THIRD-PARTY-NOTICES.txt)

[Build and test](BUILDING.md) · [Release notes](https://github.com/postmanpat-303/windcraft-plugin/releases/tag/v2.5.1) · [All SolidCraft plugins](https://github.com/postmanpat-303/solidcraft-plugins) · [Report an issue](https://github.com/postmanpat-303/windcraft-plugin/issues)

WindCraft is an independent project by Del (postmanpat). The code and original examples are available under the [MIT licence](LICENSE). See [third-party notices](THIRD-PARTY-NOTICES.txt) for bundled components and acknowledgements.
