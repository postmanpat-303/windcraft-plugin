# WindCraft

Design a single windmill or two rotors that spin in opposite directions. Mix nine blade patterns and eight colour palettes. Set each rotor’s blade count, diameter and gap, then choose a pole, stake, post clamp or no mount.

The cover is an AI illustration. The gallery animations show the generated geometry. They illustrate the motion, and actual speed depends on wind and friction.

![Double sunflower with the front and rear rotors turning in opposite directions](gallery/sun-garden.webp)

## Build your first sunflower

1. Open **Model → WindCraft** and start with **Sun garden**. The front has 12 petals. The rear has 14.
2. Leave **Use 608 bearings** off for a printed 8 mm axle and plain hubs. The pole is the only separate part for this build.
3. In **My design**, enter your pole’s actual outside diameter, from 12 to 32 mm. New designs start with 20 mm. The downloadable examples use 24.3 mm.
4. Choose **Build or update**, then **Model → Export plates**. Pick your slicer and select **Save plates**. Keep **Save workshop list** on for the hardware and assembly steps. Print the fit samples first.

**Where are my files?** Give `plates` write access to a dedicated folder during installation. **Approved folder** saves there immediately. Choose **Subfolder** and type a name like `Garden/Blue` to organise your projects. Correcting a blank or invalid name lets you retry in the same form. If your setup already shows a full path, **Browse** still works.

## Watch the assembly

[Full walkthrough · 2:01](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.2/full-assembly.mp4) · [Step-by-step guide and hardware list](https://github.com/postmanpat-303/windcraft-plugin/blob/main/ASSEMBLY.md)

![Printed axle, nose, plain hubs, sleeves and retaining key](gallery/printed-axle.webp)

## Already have 608 bearings?

Use two sealed 8 × 22 × 7 mm bearings with a partly threaded M8 × 100 mm bolt, flat washer and nylon locknut. For a bolt-free trial, enable **Print 608 axle** and test the 7.90 mm shaft and key first. Keep this trial to gentle, supervised airflow. Plain and bearing hubs use different parts.

## Explore the designs

![Two open-loop rotors](gallery/loop-dance.webp)

Download the [complete offline kit](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.4.2/WindCraft-Complete-Kit-2.4.2.zip), extract it and open **Start here.html**. It includes all 15 animated designs, five captioned videos, an interactive 3D assembly guide, editable examples and a printable checklist.

[Standalone Studio](https://github.com/postmanpat-303/windcraft-plugin/releases/download/v2.4.2/WindCraft-Studio.html) runs offline in a browser. It can save a Snapmaker U1 project directly. Use **Copy code** to bring the design into the SolidCraft plugin with **Load recipe**.

The [optional Save As companion](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.4.2/WindCraft-Save-As-2.4.2.zip) adds a separate **File → Export** destination picker. Quick saves use a dedicated write-only folder. The Windows folder tools in the kit match SolidCraft 0.78.0.

## Print settings

**Snapmaker U1** creates one multicolour project for Snapmaker Orca. Open it as a project at 100% scale and check the four PETG slots. The examples use a 0.4 mm nozzle and 0.20 mm layers. Keep the webs flat. Face the bearing pockets up on 608 hubs.

**Bambu Lab, Creality, Anycubic, OrcaSlicer and Other** export one 3MF per plate. Open each plate separately, keep the parts together and choose your own machine, material and colours. Check bed exclusions and purge areas in your slicer.

Supports and rotor brims start **off**. If the petal tips lift, try a 2 mm outer brim. Tall fittings use separate 4–6 mm brims in the U1 project. Inspect the layer preview before printing.

The supplied U1 examples and fit tests were checked in the slicer. Their toolpaths used no support material. Physical fit, outdoor durability and wind loads still need testing. Stop if anything binds, rocks or rubs.

## Inspiration and credits

WindCraft started with **BamBam Design’s** [Windmill collection](https://makerworld.com/en/collections/1329083-windmill). Thank you for sharing the [Sunflower Windmill](https://makerworld.com/en/models/425419-sunflower-windmill-customizable-system), [608 bearing version](https://makerworld.com/en/models/2588455-sunflower-windmill-608-bearing-mod), [Toroidal Windmill](https://makerworld.com/en/models/235261-toroidal-windmill-customizable-system) and [Optical Illusion Wind Spinner](https://makerworld.com/en/models/2776438-optical-illusion-wind-spinner-self-adjusting). They sparked the idea of a designer where anyone could mix and match two rotors.

Thanks to **HenryTheMaker** for the [nine-blade fan](https://makerworld.com/en/models/627135-9-blade-fan-blades) that inspired the front rotor count in Fan duet, **LCC** for the [swivelling garden spinner](https://makerworld.com/en/models/531413-toroidal-garden-spinner-with-bearings-mountable) and **Brent Peterson** for [Toroidal Propeller Lab](https://makerworld.com/en/models/1033053-toroidal-propeller-lab-customizable-rings). **Tom Sebastian and the MIT Lincoln Laboratory team** helped us understand [closed-loop propellers](https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0).

A special thank-you to **Tom Benson and the NASA Glenn Research Center team** for teaching us how [wind speed](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/) and [shape](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/effects-of-shape-on-drag/) affect drag. Their guides helped us estimate the forces on the blades and tail. With other conditions held constant, doubling the wind speed gives four times the drag.

Thanks to **Kenneth Brecher and Yann-Bor Lin** at Boston University for [Project LITE’s moiré demonstrations](https://www.bu.edu/lite/lite1/moire/index.html). Try watching the gaps between the 12 front petals and 14 rear petals. You’ll see a third pattern moving across the sunflower.

WindCraft’s models and print layouts were created independently. These credits recognise inspiration and learning. No endorsement is implied.
