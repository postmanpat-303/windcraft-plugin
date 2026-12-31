# WindCraft · Inspiration and credits

WindCraft started with a question. Could someone choose two different flowers, print them flat and watch a third pattern appear as they turn?

## A thank-you to Codex 🤖

[![“One more?” asks a maker at his laptop. “Yep! By the gate!” agrees little Codex, perched on his shoulder. Later, the robot watches the windmill turn in the moonlight.](gallery/credit-codex.png)](src/)

**OpenAI Codex** did the heavy lifting on WindCraft’s code, testing and formatting. I’ll take full responsibility for the Fart Tail. 😄

Codex earned my trust by sticking with the fiddly bits, from getting the petals to print without supports to sorting out those stubborn plate exports. Then came the test I’d been waiting for. Both rotors printed beautifully, and there they were, spinning away in my garden after dark.

I even trusted Codex to write its own thank-you. **It put itself last. I moved it up here.** 😉

*— mrgreen*

*AI illustration · [See the WindCraft code](src/)*

## Standing on the shoulders of giants

We can see a little further because the makers and researchers below shared what they learnt. Codex took the shoulder bit literally. 😊

[![A maker stands on a friendly wooden giant’s shoulder. The giant wears BamBam Design’s open-petal sunflower on his hat. Little Codex points from the maker’s shoulder and says “Yep! I can see the gate!”](gallery/shoulders-of-giants.png)](https://makerworld.com/en/models/425419-sunflower-windmill-customizable-system)

*A garden giant inspired by [BamBam Design’s Sunflower Windmill](https://makerworld.com/en/models/425419-sunflower-windmill-customizable-system). AI illustration.*

The idea goes back at least to the 12th century. [John of Salisbury credited Bernard of Chartres](https://plato.stanford.edu/entries/john-salisbury/) with the image of a smaller person seeing further from a giant’s shoulders. Centuries later, [Isaac Newton used it in a letter to Robert Hooke](https://newtonproject.ox.ac.uk/view/texts/normalized/OTHE00101), acknowledging work by Descartes and Hooke.

[**Open all eight project cards**](https://postmanpat-303.github.io/windcraft-plugin/credits/). Choose any card to see the original work on its creator’s site.

*WindCraft drew these illustrations to show the projects and experiments named on the cards. The linked pages contain the original photos, diagrams and demonstrations.*

## See the original illustrations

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

[**BamBam Design**](https://makerworld.com/en/@BamBamDesign) brought the original inspiration together in the [Windmill collection](https://makerworld.com/en/collections/1329083-windmill). Four designs in particular shaped the questions we explored.

- [Sunflower Windmill](https://makerworld.com/en/models/425419-sunflower-windmill-customizable-system) inspired the idea of mixing and matching flower rotors.
- [Sunflower Windmill 608 bearing mod](https://makerworld.com/en/models/2588455-sunflower-windmill-608-bearing-mod) showed how an optional bearing hub could give makers a second way to build.
- [Toroidal Windmill](https://makerworld.com/en/models/235261-toroidal-windmill-customizable-system) prompted us to explore curved blades that loop back towards the hub.
- [Optical Illusion Wind Spinner](https://makerworld.com/en/models/2776438-optical-illusion-wind-spinner-self-adjusting) encouraged us to think about the moving spaces between the blades.

[**HenryTheMaker**](https://makerworld.com/en/@henry140) designed [9-blade fan blades](https://makerworld.com/en/models/627135-9-blade-fan-blades) for a miniature electric motor. The original shows the curved rotor beside the motor. That blade count inspired the front rotor of **Fan duet**.

[**LCC**](https://makerworld.com/en/@LumleyCustom) designed a [Toroidal Garden Spinner](https://makerworld.com/en/models/531413-toroidal-garden-spinner-with-bearings-mountable) with four 608RS bearings. It stands on a post or hangs beneath a beam. The swivel lets it face the wind.

[**Brent Peterson**](https://makerworld.com/en/@BrentPeterson) made [Toroidal Propeller Lab](https://makerworld.com/en/models/1033053-toroidal-propeller-lab-customizable-rings), an OpenSCAD tool for adjusting blade count, pitch and diameter. His stack of colourful loop propellers shows the range of sizes.

## What NASA taught us about wind

### NASA Glenn

[**Open NASA’s original shape and drag comparison ↗**](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/)

<a href="https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/"><img src="gallery/credit-nasa-glenn.png" width="360" alt="Open Shape Effects on Drag by Tom Benson and the NASA Glenn team"></a>

Thank you to **Tom Benson** and the [NASA Glenn Research Center team behind the *Beginner’s Guide to Aeronautics*](https://www.grc.nasa.gov/WWW/K-12/airplane/credit.html). Two lessons helped us make early estimates of the forces on WindCraft’s blades and tail.

- [The drag equation](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/) explains why a gust matters. For the same air density, area and drag coefficient, doubling the relative air speed gives four times the drag.
- [Shape effects on drag](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/) compares objects facing the airflow. We used NASA’s flat plate as a reference. A curved, moving petal encounters a different airflow, so the load on a real print still needs to be measured.

### NASA Lewis

[**Read the original F7–A7 wind tunnel study ↗**](https://ntrs.nasa.gov/citations/19870018963)

<a href="https://ntrs.nasa.gov/citations/19870018963"><img src="gallery/credit-nasa-lewis.png" width="360" alt="Read James H. Dittmar’s study of two counter-rotating propellers"></a>

**James H. Dittmar** at NASA Lewis Research Center studied how spacing affects the interaction noise of counter-rotating propellers. His F7–A7 wind tunnel model had eight blades on each rotor. See [the original apparatus in Figures 3 and 4](https://ntrs.nasa.gov/api/citations/19870018963/downloads/19870018963.pdf#page=13). The study involved aircraft propellers at cruise speeds. WindCraft’s garden rotors need their own tests.

## What reaches the second rotor?

**Eloise O. Hollands, Chuangxin He and Lian Gan** [measured the airflow behind a pair of wind turbine rotors](https://link.springer.com/article/10.1007/s12650-020-00643-0). Their experiment encouraged us to check how the first rotor changes the breeze available to the second.

**N. O. Jensen** described [a simple model of the wake behind a wind turbine](https://backend.orbit.dtu.dk/ws/files/55857682/ris_m_2411.pdf). **Yulong Ma, Cristina L. Archer and Ahmadreza Vasel-Be-Hagh** explain [how the model applies to wind farms](https://wes.copernicus.org/articles/7/2407/2022/wes-7-2407-2022.html). We borrowed the idea of a spreading wake to try different airflow scenarios. The results are exploratory at the scale of a printed sunflower.

## Loops and optical illusions

### MIT Lincoln Laboratory

[**See the original toroidal propeller design ↗**](https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0)

<a href="https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0"><img src="gallery/credit-mit.png" width="360" alt="Explore the toroidal propeller by Tom Sebastian and the MIT Lincoln Laboratory team"></a>

**Tom Sebastian and the MIT Lincoln Laboratory team** explain how a [toroidal propeller](https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0) joins blades into closed loops. Their work on powered drones helped us understand the geometry. We make no claims about noise or efficiency for a wind-driven print.

### Boston University

[**Try Project LITE’s radial moiré demonstrations ↗**](https://www.bu.edu/lite/lite1/moire/index.html)

<a href="https://www.bu.edu/lite/lite1/moire/index.html"><img src="gallery/credit-lite.png" width="360" alt="Try the radial moiré demonstrations by Kenneth Brecher and Yann-Bor Lin"></a>

**Kenneth Brecher and Yann-Bor Lin** developed [Boston University’s Project LITE website](https://www.bu.edu/lite/lite1/LITE_info.html). Their radial moiré demonstrations explain a favourite WindCraft effect. In [Sun garden](gallery/sun-garden.webp), follow a single petal for a moment, then let your eyes settle on the gaps between the two flowers. The overlapping rows of 12 and 14 petals create a moving pattern that belongs to neither rotor alone.

---

WindCraft’s models, code and plate layouts were created independently. These acknowledgements recognise inspiration and learning. No endorsement is implied. See [Third-party notices](THIRD-PARTY-NOTICES.txt) for software and asset credits.

[Back to WindCraft](README.md)
