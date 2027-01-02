# WindCraft · Inspiration and credits

WindCraft started with a question. Could someone choose two different flowers, print them flat and watch a third pattern appear as they turn?

## A thank-you to Codex 🤖

[![“One more?” asks a maker at his laptop. “Yep! By the gate!” agrees little Codex, perched on his shoulder. Later, the robot watches the windmill turn in the moonlight.](gallery/credit-codex.png)](src/)

**OpenAI Codex** did the heavy lifting on WindCraft’s code, testing and formatting. I’ll take full responsibility for the Fart Tail. 😄

Codex earned my trust by sticking with the fiddly bits, from getting the petals to print without supports to sorting out those stubborn plate exports. Then came the test I’d been waiting for. Both rotors printed beautifully, and there they were, spinning away in my garden after dark.

*— mrgreen*

*AI illustration · [See the WindCraft code](src/)*

## BamBam Design: where WindCraft started

<picture><source media="(prefers-reduced-motion: reduce)" srcset="gallery/shoulders-of-giants.png"><img src="gallery/shoulders-of-giants.webp" alt="Five garden windmills spin along with the sunflower on BamBam’s hat. Codex says “They’re all spinning!” then “Die spinnen doch alle!” BamBam winks. Codex looks startled, catches on and bursts out laughing."></picture>

[**BamBam Design**](https://makerworld.com/en/@BamBamDesign) shared the [Sunflower Windmill](https://makerworld.com/en/models/425419-sunflower-windmill-customizable-system), which got us thinking about mixing and matching two flower rotors and watching the patterns between them. The original designs are available in BamBam’s [Windmill collection](https://makerworld.com/en/collections/1329083-windmill).

- [Sunflower Windmill](https://makerworld.com/en/models/425419-sunflower-windmill-customizable-system): the open-petal design that inspired WindCraft.
- [Sunflower Windmill 608 bearing mod](https://makerworld.com/en/models/2588455-sunflower-windmill-608-bearing-mod): another way to build the hub.
- [Toroidal Windmill](https://makerworld.com/en/models/235261-toroidal-windmill-customizable-system): curved blades that loop back towards the hub.
- [Optical Illusion Wind Spinner](https://makerworld.com/en/models/2776438-optical-illusion-wind-spinner-self-adjusting): moving patterns between the blades.

WindCraft is our own independent design, inspired by what other makers have shared. We make the [source code](https://github.com/postmanpat-303/windcraft-plugin/tree/main/src), [WindCraft Studio](https://postmanpat-303.github.io/windcraft-plugin/studio/), [printable plates](https://github.com/postmanpat-303/windcraft-plugin/releases/download/kit-2.7.0/WindCraft-Complete-Kit-2.7.0.zip), design recipes and [assembly instructions](https://github.com/postmanpat-303/windcraft-plugin/blob/main/ASSEMBLY.md) available because we want people to try things, learn, improve them and share what they discover. That's the reason we keep it open. Please visit the original projects, credit their creators and respect each project's licence.

[**Illustrated credits**](https://postmanpat-303.github.io/windcraft-plugin/credits/)

*WindCraft drew these illustrations to show the projects and experiments we learnt from. The animations illustrate the ideas. The original studies give the measurements.*

## See the original photos and diagrams

| What to look for | Reference |
| --- | --- |
| The drag on a plate, a sphere and a streamlined body | [NASA Glenn’s shape comparison](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/) |
| The layout of a two-rotor experiment | [Hollands, He and Gan · Figure 1](https://link.springer.com/article/10.1007/s12650-020-00643-0#Fig1) |
| The two ends of a blade joining into a loop | [MIT Lincoln Laboratory’s toroidal propeller](https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0) |
| A moving pattern appearing between two sets of spokes | [Boston University’s Project LITE demonstrations](https://www.bu.edu/lite/lite1/moire/index.html) |

## The makers behind the ideas

| [![BamBam Design · Sunflower Windmill](gallery/credit-bambam.png)](https://makerworld.com/en/models/425419-sunflower-windmill-customizable-system) | [![HenryTheMaker · Nine-blade fan](gallery/credit-henry.png)](https://makerworld.com/en/models/627135-9-blade-fan-blades) |
| :---: | :---: |
| [![LCC · Toroidal Garden Spinner](gallery/credit-lcc.png)](https://makerworld.com/en/models/531413-toroidal-garden-spinner-with-bearings-mountable) | [![Brent Peterson · Toroidal Propeller Lab](gallery/credit-peterson.png)](https://makerworld.com/en/models/1033053-toroidal-propeller-lab-customizable-rings) |

[**HenryTheMaker**](https://makerworld.com/en/@henry140) designed [9-blade fan blades](https://makerworld.com/en/models/627135-9-blade-fan-blades) for a miniature electric motor. The original shows the curved rotor beside the motor. That blade count inspired the front rotor of **Fan duet**.

[**LCC**](https://makerworld.com/en/@LumleyCustom) designed a [Toroidal Garden Spinner](https://makerworld.com/en/models/531413-toroidal-garden-spinner-with-bearings-mountable) with four 608RS bearings. It stands on a post or hangs beneath a beam. The swivel lets it face the wind.

[**Brent Peterson**](https://makerworld.com/en/@BrentPeterson) made [Toroidal Propeller Lab](https://makerworld.com/en/models/1033053-toroidal-propeller-lab-customizable-rings), an OpenSCAD tool for adjusting blade count, pitch and diameter. His stack of colourful loop propellers shows the range of sizes.

## Why three blades?

![A commercial wind turbine with one three-blade rotor and the two independently turning rows of 12 and 14 petals on WindCraft’s Sun Garden.](gallery/three-and-26.webp)

*WindCraft animation · The sunflower uses the 180 mm Sun Garden model. The two designs are shown at different scales and the speeds are illustrative.*

Wind farm blades are long, slim wings. Air flowing over them produces lift. Part of that force pulls the blades round and the rotor drives a generator. The [U.S. Department of Energy’s guide to wind turbines](https://www.energy.gov/cmei/systems/how-do-wind-turbines-work) explains how the motion becomes electricity.

Two blades can do the job. Three, spaced 120° apart, give a smoother ride as the turbine turns to face the wind. A fourth blade of the same length adds weight and cost without sweeping a bigger circle. [TÜV NORD’s explanation of blade count](https://www.tuev-nord.de/en/knowledge/explore/why-do-wind-turbines-have-only-three-blades/) helped us understand why the extra power rarely justifies it.

My sunflower has a different job. Its 12 front petals and 14 rear petals make [a third pattern out of the daylight between them](#boston-university).

## What NASA taught us about wind

### NASA Glenn

[**Shape Effects on Drag**](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/)

<a href="https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/"><img src="gallery/spin-drag.webp" width="420" alt="Air separates behind a flat plate and follows a streamlined shape more closely."></a>

Thank you to **Tom Benson** and the [NASA Glenn Research Center team behind the *Beginner’s Guide to Aeronautics*](https://www.grc.nasa.gov/WWW/K-12/airplane/credit.html). Two lessons helped us make early estimates of the forces on WindCraft’s blades and tail.

- [The drag equation](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/) explains why a gust matters. For the same air density, area and drag coefficient, doubling the relative air speed gives four times the drag.
- [Shape effects on drag](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/) compares objects facing the airflow. We used NASA’s flat plate as a reference. A curved, moving petal encounters a different airflow, so the load on a real print still needs to be measured.

### NASA Lewis

[**F7–A7 wind tunnel study**](https://ntrs.nasa.gov/citations/19870018963)

<a href="https://ntrs.nasa.gov/citations/19870018963"><img src="gallery/spin-wake.webp" width="420" alt="The gap changes between two eight-bladed propellers turning in opposite directions."></a>

**James H. Dittmar** at NASA Lewis Research Center studied how spacing affects the interaction noise of counter-rotating propellers. His F7–A7 wind tunnel model had eight blades on each rotor. See [the original apparatus in Figures 3 and 4](https://ntrs.nasa.gov/api/citations/19870018963/downloads/19870018963.pdf#page=13). The study involved aircraft propellers at cruise speeds. WindCraft’s garden rotors need their own tests.

## What reaches the second rotor?

**Eloise O. Hollands, Chuangxin He and Lian Gan** [measured the airflow behind a pair of wind turbine rotors](https://link.springer.com/article/10.1007/s12650-020-00643-0). Their experiment encouraged us to check how the first rotor changes the breeze available to the second.

**N. O. Jensen** described [a simple model of the wake behind a wind turbine](https://backend.orbit.dtu.dk/ws/files/55857682/ris_m_2411.pdf). **Yulong Ma, Cristina L. Archer and Ahmadreza Vasel-Be-Hagh** explain [how the model applies to wind farms](https://wes.copernicus.org/articles/7/2407/2022/wes-7-2407-2022.html). We borrowed the idea of a spreading wake to try different airflow scenarios. The results are exploratory at the scale of a printed sunflower.

## Loops and optical illusions

### MIT Lincoln Laboratory

[**Toroidal Propeller**](https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0)

<a href="https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0"><img src="gallery/spin-loop.webp" width="420" alt="A highlight traces a blade as its tip curves back to join its neighbour."></a>

**Tom Sebastian and the MIT Lincoln Laboratory team** explain how a [toroidal propeller](https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0) joins blades into closed loops. Their work on powered drones helped us understand the geometry. We make no claims about noise or efficiency for a wind-driven print.

### Boston University

[**Project LITE · Radial moiré demonstrations**](https://www.bu.edu/lite/lite1/moire/index.html)

<a href="https://www.bu.edu/lite/lite1/moire/index.html"><img src="gallery/spin-moire.webp" width="420" alt="In this WindCraft example, two rings of 12 and 14 petals reveal moving patches of light."></a>

**Kenneth Brecher and Yann-Bor Lin** developed [Boston University’s Project LITE website](https://www.bu.edu/lite/lite1/LITE_info.html). Their radial moiré demonstrations explain a favourite WindCraft effect. In [Sun garden](gallery/sun-garden.webp), follow a single petal for a moment, then let your eyes settle on the gaps between the two flowers. The overlapping rows of 12 and 14 petals create a moving pattern that belongs to neither rotor alone.

---

WindCraft’s models, code and plate layouts were created independently. These acknowledgements recognise inspiration and learning. No endorsement is implied. See [Third-party notices](THIRD-PARTY-NOTICES.txt) for software and asset credits.

[Back to WindCraft](README.md)

---

With a nod to *The Matrix* (1999)

**What you do from here is up to you.**
