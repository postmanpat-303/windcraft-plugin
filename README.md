# WindCraft

Design a printable windmill with one rotor or two layers that turn in opposite directions. Preview the motion in WindCraft Studio, build the assembly in SolidCraft or go straight to the slicer.

**[Open in SolidCraft Workshop](https://workshop.solidcraft.io/plugin/mrgreen/windcraft)** · **[Download the plugin · v2.4.1](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/windcraft-2.4.1.zip)** · [Standalone Studio](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/WindCraft-Studio.html) · [Complete kit with animated guide](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.4.1/WindCraft-Complete-Kit-2.4.1.zip) · [All 15 designs](gallery/README.md) · [Assembly videos](ASSEMBLY.md)

[![WindCraft with a golden double sunflower, a turquoise loop spinner and a berry rose](gallery/windcraft.png)](gallery/README.md)

*AI-generated cover illustration. The animations below use WindCraft’s 3D geometry.*

## Start without a bolt

The **double sunflower** has a 12-petal front rotor and a 14-petal rear rotor. Watch the gaps between them as they pass. The travelling pattern appears even though each flower turns at a steady speed.

| Sun garden | Loop dance | Tidal rings |
| --- | --- | --- |
| ![Double sunflower](gallery/sun-garden.webp) | ![Open-loop pair](gallery/loop-dance.webp) | ![Ripple pair](gallery/tidal-rings.webp) |
| Printed axle by default | Open, curved blades | Moving bands of colour |

Choose from nine blade patterns and eight palettes. Set 5–20 blades per rotor, a 120–240 mm diameter and a 12–32 mm round pole. You can also use a stake, post clamp or no mount.

## Studio or the SolidCraft plugin?

| I want to… | Best place to start |
| --- | --- |
| Watch the two layers spin, change their relative speeds or try an optical effect | [Standalone Studio](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/WindCraft-Studio.html) in a browser |
| Print on a Snapmaker U1 | Either tool. Studio can save a complete 3MF directly. |
| Keep editing the settings without CAD | **Save design** in Studio. Open the JSON file in Studio to continue. |
| Check fit against a part I designed, or reopen a `.sc` assembly | [SolidCraft plugin](https://workshop.solidcraft.io/plugin/mrgreen/windcraft). The recipe and individual mesh parts travel with the CAD document. |
| Choose Bambu Lab, Creality, Anycubic, OrcaSlicer or Other | **Model → Export plates** in SolidCraft. Choose your actual printer, material and colours in the slicer. |

**For a quick print**, download [Studio](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/WindCraft-Studio.html) and open the HTML file in a browser. It works offline without SolidCraft. Check your pole size, choose **Save Snapmaker U1 3MF** and open the file as a project in Snapmaker Orca. For individual meshes and plates, use **Separate STLs & plates**. The optional **Buy me a coffee** link opens a separate website only when you select it.

**To move a design into SolidCraft**, select **Copy code** in Studio. In **Model → WindCraft**, set **Start with** to **Load recipe**, paste into **Recipe** and choose **Build or update**.

### Fitting the windmill to a custom bracket

Model your bracket first. Build the windmill and check the clearance against the bracket. In a test with a bracket blank, changing the pole from 20 to 28.4 mm rebuilt the 15 windmill parts, kept the original bracket and exported six WindCraft plates. Export a custom bracket separately.

Keep the generated mesh parts together, unchanged and last in the timeline while you adjust the WindCraft settings. If you change those parts or add later features, WindCraft blocks updates and plate export to protect your work. Copy the recipe from **WindCraft report** and use **Load recipe** in a fresh design to regenerate the windmill on its own.

## Install the SolidCraft plugin

1. With SolidCraft 0.78 or later, select **Open in SolidCraft** on the [Workshop page](https://workshop.solidcraft.io/plugin/mrgreen/windcraft). You can also use **Preferences → Plugins → Install from URL** and paste `postmanpat-303/windcraft-plugin`. Alternatively, download the [WindCraft plugin ZIP](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/windcraft-2.4.1.zip) and select **Install plugin**. Leave the ZIP intact.
2. Review the package. For quick saves, grant `plates` write access to one dedicated folder. Windows users can confirm the location with **Change WindCraft folder.exe** from the [complete kit](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.4.1/WindCraft-Complete-Kit-2.4.1.zip). Keep the Windows tools beside the two plugin ZIPs.
3. For a one-off destination, install the [optional Save As companion](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.4.1/WindCraft-Save-As-2.4.1.zip) using **Install plugin**. It adds **File → Export → Additional Formats → Export WindCraft plates**. Choose a folder or ZIP there.
4. Open **Model → WindCraft**. Try **Starter pair → Sun garden**. For a custom design, choose **My design**, enter the pole size and select **Build or update**.
5. Select **Model → Export plates**. Pick a slicer, check the destination and leave **Save workshop list** selected for a matching shopping list. Try **Fit samples only** before the full kit.

## Try it offline

Extract the [complete kit](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.4.1/WindCraft-Complete-Kit-2.4.1.zip) and open **Start here.html**. Play the 15-design slideshow, copy a recipe or watch the close-ups. The printed axle is the default. No 608 bearings or steel bolt are needed for that version.

## Pick an axle

| Build | Extra hardware for the double sunflower | Watch | Snapmaker U1 |
| --- | --- | --- | --- |
| **A · Printed axle** | Round pole only. Plain hubs, shaft, sleeves and key are printed. | [1:03](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/printed-axle.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/printed-axle-u1.3mf) |
| **B · Printed 608 shaft** | Round pole and two sealed 608 bearings. Trial for gentle, supervised airflow. | [1:09](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/printed-608-shaft.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/printed-608-shaft-u1.3mf) |
| **C · Steel axle** | Round pole, two sealed 608 bearings, M8 × 100 mm partly threaded bolt, washer and locknut. | [1:07](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/steel-bolt.mp4) | [Six plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/steel-bolt-u1.3mf) |

All three examples use a **24.3 mm round pole**. A new plugin design starts with a **20 mm** pole. Measure the outside diameter and set your own size before building the mount.

[Watch the full assembly · 2:01](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/full-assembly.mp4) · [Interactive cutaway guide](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.1/WindCraft-Assembly.html) · [Hardware checklist](examples/hardware.pdf) · [Editable examples and print times](ASSEMBLY.md)

## Print settings

**Snapmaker U1** creates one multicolour project for Snapmaker Orca. Open it as a project at 100% scale and check the four PETG slots. The examples use a 0.4 mm nozzle and 0.20 mm layers. Keep the webs flat. Face the bearing pockets up on 608 hubs.

**Bambu Lab, Creality, Anycubic, OrcaSlicer and Other** export one 3MF per plate. Open each plate separately, keep the parts together and choose your own machine, material and colours. Check bed exclusions and purge areas in your slicer.

Supports and rotor brims start **off**. If the petal tips lift, try a 2 mm outer brim. Tall fittings use separate 4–6 mm brims in the U1 project. Inspect the layer preview before printing.

The supplied U1 examples and fit tests were checked in the slicer. Their toolpaths used no support material. Physical fit, outdoor durability and wind loads still need testing. Stop if anything binds, rocks or rubs.

## Access and updates

The main plugin builds mesh parts from editable settings, reads the open design and stores WindCraft preferences. Quick saves use a write-only folder that you choose. The companion returns files through SolidCraft’s export dialog. Neither plugin has network access or starts a print.

When plugin update checks are enabled, SolidCraft checks this repository for new WindCraft releases. The optional exporter and the Windows tools are distributed separately. Match them to your main plugin version. The supplied Windows helpers target SolidCraft 0.78.0.

## Project

[Build and test](BUILDING.md) · [Release notes](https://github.com/postmanpat-303/windcraft-plugin/releases/tag/v2.4.1) · [All SolidCraft plugins](https://github.com/postmanpat-303/solidcraft-plugins) · [Report an issue](https://github.com/postmanpat-303/windcraft-plugin/issues)

WindCraft is an independent project by Del (postmanpat). The code and original examples are available under the [MIT licence](LICENSE). See [third-party notices](THIRD-PARTY-NOTICES.txt) for bundled components and acknowledgements.
