# WindCraft

Design a printable windmill with one rotor or two layers that turn in opposite directions. Preview the motion in WindCraft Studio, build the assembly in SolidCraft or go straight to the slicer.

**[▶ Watch the printed windmill in the garden · 0:38](https://postmanpat-303.github.io/windcraft-plugin/garden/)** · [See the clip on GitHub](GARDEN.md)

**[Open in SolidCraft Workshop](https://workshop.solidcraft.io/plugin/mrgreen/windcraft)** · **[Download the plugin · v2.7.0](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/windcraft-2.7.0.zip)** · [Standalone Studio](https://postmanpat-303.github.io/windcraft-plugin/studio/) · [Complete kit with animated guide](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.7.0/WindCraft-Complete-Kit-2.7.0.zip) · [All 15 designs](gallery/README.md) · [Interactive assembly player](https://postmanpat-303.github.io/windcraft-plugin/) · [Assembly guide](ASSEMBLY.md)

[![WindCraft with a golden double sunflower, a turquoise loop spinner and a berry rose](gallery/windcraft.png)](gallery/README.md)

*AI-generated cover illustration. The garden clip shows a real print. The design previews use WindCraft’s 3D geometry.*

## Did I get the colours backwards?

I printed the light rotor out front. Watch my garden test, then see what happens when I swap the colours in Studio.

<p align="center">
  <a href="https://postmanpat-303.github.io/windcraft-plugin/vote/"><img src="gallery/light-or-dark.webp" alt="Garden test and animated comparison of light and dark front rotors" width="324"></a><br>
  <a href="https://workshop.solidcraft.io/plugin/mrgreen/windcraft?tab=comments"><img src="gallery/light-or-dark.png" alt="Which would you print? A has the light rotor in front. B has the dark one in front." width="324"></a>
</p>

**[Vote A or B in Workshop Comments](https://workshop.solidcraft.io/plugin/mrgreen/windcraft?tab=comments)** · [Play the 15-second film](https://postmanpat-303.github.io/windcraft-plugin/vote/) · [Try both colours](VOTE.md)

What catches your eye as they turn?

## WindCraft after dark

Watch the spaces between the blades as the wind picks up. Select the picture to pause, slow down or watch full screen.

<p align="center">
  <a href="https://postmanpat-303.github.io/windcraft-plugin/garden/"><img src="gallery/windcraft-after-dark.webp" alt="Play the garden test. Two wavy printed rotors turn on a pole at night." width="252"></a><br>
  <a href="https://postmanpat-303.github.io/windcraft-plugin/garden/"><strong>▶ Play the garden test · 0:38</strong></a> · <a href="https://postmanpat-303.github.io/windcraft-plugin/garden/windcraft-after-dark.mp4">Open MP4</a>
</p>

## Start without a bolt

[**Why three blades on a turbine and 26 petals on a sunflower?**](CREDITS.md#why-three-blades) · [Try the blade experiment](https://postmanpat-303.github.io/windcraft-plugin/why-three/)

The **double sunflower** has a 12-petal front rotor and a 14-petal rear rotor. Watch the gaps between them as they pass. The travelling pattern appears even though each flower turns at a steady speed.

| Sun garden | Loop dance | Tidal rings |
| --- | --- | --- |
| ![Double sunflower](gallery/sun-garden.webp) | ![Open-loop pair](gallery/loop-dance.webp) | ![Ripple pair](gallery/tidal-rings.webp) |
| Printed axle by default | Open, curved blades | Moving bands of colour |

Choose from nine blade patterns and eight palettes. Set 5–20 blades per rotor, a 120–240 mm diameter and a 12–32 mm round pole. You can also use a stake, post clamp or no mount.

**Pick your own colours in [Studio](https://postmanpat-303.github.io/windcraft-plugin/studio/)**. Expand **Rotors → Custom colours**. Select the front and rear swatches or enter hex codes such as **#39DAD3** and **#7322B6**. The arrows swap the two colours. Select a palette above to go back. **Save design** keeps the exact colours, as do the U1 project and rotor plate 3MF files. Select matching filaments in your slicer. STL files contain geometry only.

**Reset one slider** by double-clicking its handle, double-tapping it on a phone or pressing Enter with the slider focused. Hover over the slider to see the default. Choose **Undo** to get your previous setting back. The separate reset button in the header returns the whole design to the double sunflower.

## Try the wind where you live

[**Open WindCraft Studio**](https://postmanpat-303.github.io/windcraft-plugin/studio/) · [**Download the offline Studio ZIP**](https://postmanpat-303.github.io/windcraft-plugin/studio/WindCraft-Studio.zip) · [Wind data and method](tools/wind-atlas/)

1. Under **Wind check**, move the slider from calm to a breeze. Studio uses **km/h** by default. Flick the switch to **mph** without changing the wind. Press **Play** if the preview is paused.
2. Select **Wind by region**, search for a place and try its yearly average. Choose a month or tap one of the twelve bars to see how the wind changes through the year.
3. Choose **Compare 9 blade patterns**. Look at which rotors could start, how far the tips might bend and how much space remains. Use **Try** to apply a suggestion or **Undo** to go back. Selecting a place alone keeps your blades.

[![Dublin in Studio. The sunflower preview and monthly wind bars sit beside a suggestion to try a toroidal pair.](gallery/region-wind.png)](https://postmanpat-303.github.io/windcraft-plugin/studio/)

The preview speeds up with wind and checks each rotor’s estimated starting speed separately. Animation speed is scaled for visibility. Actual RPM depends on the print, friction and airflow.

Studio includes yearly and monthly means for 258 countries and territories and 4,545 regional choices. These estimates use **NASA POWER data for 2001–2020 at 10 m above ground**. You can try other speeds with the slider. A low garden pole, nearby fences and gusts can give very different results. Check the fit and try your print in a light breeze. The lookup works offline and needs no location permission.

## Swap the tail vane

![Acid Smiley, Shamrock and Fart Tail by mrgreen with a custom WIND shield](gallery/community-vanes.png)

Choose a mount, then open **My design → Mounting and fit → Tail**. Pick **Community vanes** for **Acid Smiley**, **Shamrock** or **Fart Tail** by mrgreen. Choose **Paste a vane code** to try **WV1-SHIELD-CORAL-WIND** on your own rotors. **Create your own** lets you add up to four letters or digits to a round badge, shield or pennant.

**Try Fart Tail**. The yellow puff has three curled openings. Choose it from the list or paste **WV1-FART**. [Get its editable sketch and flat 3MF](https://github.com/postmanpat-303/windcraft-plugin/tree/main/examples/vanes/WV1-FART).

Already have a windmill? Choose **Export plates → Parts → Tail vane only** and reuse both keys. In 2.6 or later, choose **Model → Share to community** to prepare an editable SolidCraft part, a flat 3MF, a picture and suggested listing text. You decide what to publish. In 2.5, the preset export is called **Workshop vane pack**.

**Leaf veins** sits below **Tail** in the designer and Studio. Leaf and Arrow keep their original centre ridge by default. Turn it off for a flat back and front. On community vanes and your own templates, turn it on for a 0.6 mm branching pattern. Print the raised face up. A WC2 recipe saves the setting. A WV1 code shares the outline, so check the switch after pasting it.

[**Browse community vanes on Workshop**](https://workshop.solidcraft.io/search?q=windcraft-vane&kind=model&sort=new) · Newest models first

**Sharing a tail?** Name your model **WindCraft · Your design · Tail vane**. Add the tags **windcraft-vane**, **windcraft**, **tail-vane** and **windmill**. Link back to WindCraft and include your code if it still recreates the part. The search shows matching public models once Workshop indexes them. The plugin’s built-in examples are a separate selection.

### Autofill the Workshop form

[**Try the example and see the pictures**](https://postmanpat-303.github.io/windcraft-plugin/share/setup/) · [**Windows setup instructions**](docs/SHARING.md#optional-browser-helper)

Use the optional [**WindCraft Workshop drafts browser extension**](docs/SHARING.md#optional-browser-helper) to fill the **name, summary, formatted description and tags** together. In **Upload a model**, choose **Share a WindCraft vane**, load the ZIP or **Workshop.txt**, preview your post and select **Fill Workshop draft**. For a hand-drawn pack, the helper reads the name, piece count and vein setting. Check the mounting end before filling the form.

You attach the files, review rights and publish. You can also [prepare a draft and copy each field](https://postmanpat-303.github.io/windcraft-plugin/share/) without installing anything.

[**Get the six examples and sharing instructions**](https://github.com/postmanpat-303/windcraft-plugin/tree/main/examples/vanes)

## Studio or the SolidCraft plugin?

| I want to… | Best place to start |
| --- | --- |
| Watch the two layers spin, change their relative speeds or try an optical effect | [Standalone Studio](https://postmanpat-303.github.io/windcraft-plugin/studio/) in a browser |
| Print on a Snapmaker U1 | Either tool. Studio can save a complete 3MF directly. |
| Keep editing the settings without CAD | **Save design** in Studio. Open the JSON file in Studio to continue. |
| Check fit against a part I designed, or reopen a `.sc` assembly | [SolidCraft plugin](https://workshop.solidcraft.io/plugin/mrgreen/windcraft). The recipe and individual mesh parts travel with the CAD document. |
| Choose Bambu Lab, Creality, Anycubic, OrcaSlicer or Other | **Model → Export plates** in SolidCraft. Choose your actual printer, material and colours in the slicer. |

**For a quick print**, open [Studio](https://postmanpat-303.github.io/windcraft-plugin/studio/) in a browser. For offline use, extract [the Studio ZIP](https://postmanpat-303.github.io/windcraft-plugin/studio/WindCraft-Studio.zip) and open **WindCraft Studio.html**. Check your pole size, choose **Save Snapmaker U1 3MF** and open the file as a project in Snapmaker Orca. For individual meshes and plates, use **Separate STLs & plates**. The optional **Buy me a coffee** link opens a separate website only when you select it.

### Bring your colours into SolidCraft

1. Open **Rotors → Custom colours** in [Studio](https://postmanpat-303.github.io/windcraft-plugin/studio/). Choose a front and rear colour, then select **Copy code** under **SolidCraft**.
2. In **WindCraft 2.7.0 or later**, choose **Model → WindCraft → Start with → Load recipe**. Paste the full code into **Recipe**. Check the two colour values and select **Build or update**.
3. Reopen **My design** to change the blades or mount. Leave **Use Studio colours** on to keep the pair. Turn it off to choose a preset. **WindCraft report → Design code** sends the same colours back to Studio.

**Try a turquoise and purple sunflower** with this code

```text
WC2/sunflower/match/9/180/85/12/14/52/55/1/12/12/0/pole/leaf/eclipse~39DAD3~7322B6
```

**Upgrading from 2.6?** Update the Save As companion too if you use it. Earlier named codes still work. If you saved a Studio design with custom colours, open the JSON in the new Studio and copy the code again. Older codes alone contain only a preset name. Printer settings and wind speed stay local.

### Fitting the windmill to a custom bracket

Model your bracket first. Build the windmill and check the clearance against the bracket. In a test with a bracket blank, changing the pole from 20 to 28.4 mm rebuilt the 15 windmill parts, kept the original bracket and exported six WindCraft plates. Export a custom bracket separately.

Save your design before editing generated parts. For a hand-drawn tail, keep the mount and key slots in place, hide the old vane and show the replacement. **Export plates** can use a supported replacement with the original kit. To rebuild after unrelated edits, copy the code from **WindCraft report**, then use **Load recipe** in a fresh design. A recipe only restores generated parts.

## Install the SolidCraft plugin

1. With SolidCraft 0.78 or later, select **Open in SolidCraft** on the [Workshop page](https://workshop.solidcraft.io/plugin/mrgreen/windcraft). You can also use **Preferences → Plugins → Install from URL** and paste `postmanpat-303/windcraft-plugin`. Alternatively, download the [WindCraft plugin ZIP](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/windcraft-2.7.0.zip) and select **Install plugin**. Leave the ZIP intact.
2. Grant `plates` write access to a dedicated folder you can find easily, such as **Documents → WindCraft plates**. SolidCraft stores that choice. With this permission, your first quick save works immediately.
3. For a one-off destination, install the [optional Save As companion](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.7.0/WindCraft-Save-As-2.7.0.zip) using **Install plugin**. It adds **File → Export → Additional Formats → Export WindCraft plates**. Choose a folder or ZIP there.
4. Open **Model → WindCraft**. Try **Starter pair → Sun garden**. For a custom design, choose **My design**, enter the pole size and select **Build or update**.
5. In **Model → Export plates**, choose your slicer and select **Save plates**. Keep **Save workshop list** selected for a matching hardware list. Try **Fit samples only** before the full kit.

### Where do my plates go?

**Approved folder** means the folder you chose during installation. SolidCraft keeps its full path private from the plugin. Choose **Subfolder** and type `Garden/Blue` to create two nested folders there. If a name is blank or invalid, correct it and select **Save plates** again. Failed saves do not use a project number. WindCraft remembers the last successful destination.

**Saving to a different drive?** The **Browse** button in **Export plates** can only select the approved folder or a folder inside it. If SolidCraft reports “file path has no applicable folder grant”, browse back to that folder or cancel and reopen **Export plates**. For a one-off save elsewhere, use **File → Export → Additional Formats → WindCraft plates**, then pick **Folder** or **ZIP** with the Save As companion.

**Changed a tail by hand?** Save your editable design first. In WindCraft 2.6, show your replacement vane and hide or suppress the original. Choose **Export plates** or **Share to community**. For a hand-drawn vane, both forms offer **Leaf veins** on the exported copy. Raised badges print separately. See [the fitting checks and sharing steps](docs/SHARING.md#hand-drawn-vanes).

On Windows, **Change WindCraft folder.exe** in the [complete kit](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.7.0/WindCraft-Complete-Kit-2.7.0.zip) shows the current path. Choose **Open** to see your files, or **Use this folder** to confirm a default. Reopen **Export plates** to see the full path and **Browse**. Existing setups with a confirmed path keep that view. Keep the matching ZIPs and Windows tools together.

If SolidCraft reports **permission denied**, open **Preferences → Plugins → Install plugin**, review the same ZIP, choose a dedicated folder for `plates` and grant write access. Reopen **Export plates**. You can also use the optional File exporter to choose a one-off destination.

## Try it offline

Extract the [complete kit](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.7.0/WindCraft-Complete-Kit-2.7.0.zip) and open **Start here.html**. Play the 15-design slideshow, copy a recipe or watch the close-ups. The printed axle is the default. No 608 bearings or steel bolt are needed for that version.

## Choose an assembly tutorial

**[Open the interactive assembly player](https://postmanpat-303.github.io/windcraft-plugin/)** · Choose your hardware below. Press **Play** or **Pause**, slow the motion to ¼ speed or turn on **Pause after each step**. **Replay step** shows one operation again. Drag the model to look behind a part.

| Build | Extra hardware for the double sunflower | MP4 | Snapmaker U1 |
| --- | --- | --- | --- |
| **[A · All printed · No bearings](https://postmanpat-303.github.io/windcraft-plugin/#plain)** | Round pole only. Plain hubs, shaft, sleeves and key are printed. | [1:03](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/printed-axle.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/printed-axle-u1.3mf) |
| **[B · Printed shaft + two 608 bearings](https://postmanpat-303.github.io/windcraft-plugin/#keyed)** | Round pole and two sealed 608 bearings. Trial for gentle, supervised airflow. | [1:09](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/printed-608-shaft.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/printed-608-shaft-u1.3mf) |
| **[C · M8 × 100 mm steel bolt + two 608 bearings](https://postmanpat-303.github.io/windcraft-plugin/#steel)** | Round pole, two sealed 608 bearings, M8 × 100 mm partly threaded bolt, washer and locknut. | [1:07](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/steel-bolt.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/steel-bolt-u1.3mf) |

All three examples use a **24.3 mm round pole**. A new plugin design starts with a **20 mm** pole. Measure the outside diameter and set your own size before building the mount.

[Watch the full assembly · 2:01](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.7.0/full-assembly.mp4) · [D · Tail and pole for every build](https://postmanpat-303.github.io/windcraft-plugin/#mount) · [Hardware checklist](examples/hardware.pdf) · [Editable examples and print times](ASSEMBLY.md)

## Print settings

**Snapmaker U1** creates one multicolour project for Snapmaker Orca. Open it as a project at 100% scale and check the four PETG slots. The examples use a 0.4 mm nozzle and 0.20 mm layers. Keep the webs flat. Face the bearing pockets up on 608 hubs.

**Bambu Lab, Creality, Anycubic, OrcaSlicer and Other** export one 3MF per plate. Open each plate separately, keep the parts together and choose your own machine, material and colours. Check bed exclusions and purge areas in your slicer.

Supports and rotor brims start **off**. If the petal tips lift, try a 2 mm outer brim. Tall fittings use separate 4–6 mm brims in the U1 project. Inspect the layer preview before printing.

The supplied U1 examples and fit tests were checked in the slicer. Their toolpaths used no support material. Physical fit, outdoor durability and wind loads still need testing. Stop if anything binds, rocks or rubs.

## Access and updates

The main plugin builds mesh parts, reads the open design’s geometry, history and colours for export, and stores WindCraft preferences. Quick saves use a write-only folder that you choose. The companion returns files through SolidCraft’s export dialog. Neither plugin has network access or starts a print.

When plugin update checks are enabled, SolidCraft checks this repository for new WindCraft releases. The optional exporter and the Windows tools are distributed separately. Match them to your main plugin version. The supplied Windows helpers target SolidCraft 0.78.0.

## Project

[Illustrated project cards](https://postmanpat-303.github.io/windcraft-plugin/credits/) · [Inspiration and credits](CREDITS.md) · [Third-party notices](THIRD-PARTY-NOTICES.txt)

[Build and test](BUILDING.md) · [Release notes](https://github.com/postmanpat-303/windcraft-plugin/releases/tag/v2.7.0) · [All SolidCraft plugins](https://github.com/postmanpat-303/solidcraft-plugins) · [Report an issue](https://github.com/postmanpat-303/windcraft-plugin/issues)

WindCraft is an independent project by Del (postmanpat). The code and original examples are available under the [MIT licence](LICENSE). See [third-party notices](THIRD-PARTY-NOTICES.txt) for bundled components and acknowledgements.
