# Print the WindCraft mount without supports

Keep the supplied orientation and 100% scale for every part. See the [assembly guide](../ASSEMBLY.md) for the fitting order. Measure the outside diameter of your pole before you print the socket.

## What you will need

Choose **one axle** and **one mount**. Quantities are per complete spinner. Bolt lengths are measured under the head. All dimensions below are in millimetres. Use corrosion-resistant hardware.

| Axle | Purchased parts |
|---|---|
| Double rotor, steel bolt and 608 bearings | 2 × [SKF W 608-2RS1 bearings](https://docs.rs-online.com/c542/A700000009066022.pdf), 8 × 22 × 7. 1 × partially threaded M8 × 1.25 × **100** hex bolt, DIN 931 or ISO 4014. 1 × M8 flat washer and 1 × M8 DIN 985 nylon-insert locknut. |
| Single rotor, steel bolt and 608 bearing | 1 × the same bearing. 1 × partially threaded M8 × 1.25 × **70** hex bolt. 1 × M8 flat washer and 1 × M8 DIN 985 nylon-insert locknut. |
| Printed 7.90 mm shaft and 608 bearings, trial | One sealed 608 per rotor. Print the shaft, key, 608 cap and matching spacers. Omit the bolt, washer and nut. |
| Printed 8 mm axle with plain hubs, default | No axle hardware. Print the shaft, sleeves, cap and retaining key. |

| Mount | Additional purchases |
|---|---|
| Round pole | 1 × straight, rigid pole of the selected outside diameter. Allow enough length for the installation and anchorage. The model shows only a 110 mm reference segment. |
| Ground stake | No additional hardware. Print the stake. |
| Post clamp | 2 × [fully threaded M6 × 1.0 × 80 hex bolts](https://www.westfieldfasteners.co.uk/Bolts-Screws-Metric/Hex-Bolt-Full-Thread-M6x80-A4-80-Stainless.html), DIN 933 or ISO 4017. 4 × M6 flat washers and 2 × M6 DIN 985 nylon-insert locknuts. Fits an upright rectangular post 24–40 wide and 20–34 deep. |

Use [ISO 7089 flat washers](https://www.salhydro.fi/en/product/adapters-and-pipe-fittings/din125-flat-washer-zinc-plated), 8.4 × 16 × 1.6 for M8 and 6.4 × 12 × 1.6 for M6. The M8 washer sits behind the yoke under the locknut. The clamp takes a washer under each bolt head and each nut. The tail, swivel and socket use printed keys.

For example, the **double 608 spinner with a steel bolt on a pole** needs two bearings, one 100 mm M8 bolt, one M8 washer, one M8 locknut and one pole. Check that the actual smooth bolt shank slips through both bearings by hand. Keep each bearing on the smooth section.

## Size and drill the pole

1. Measure the **outside diameter** across several directions within the top 41 mm, including any coating. For a straight round pole, enter the measured value from **12 to 32 mm** to two decimal places. A 1-inch outside diameter is 25.4 mm. Nominal pipe labels can differ from the measured outside diameter.
2. Print the matching mast and socket key together. The model adds 0.6 mm to the measured diameter for the straight bore, or 0.3 mm per side. It adds 15 mm to the pole diameter for the overall key length. The rotor bore correction does not change this fit.
3. Use a pole suitable for a 6 mm through-hole. This cut leaves only 3 mm of material on either side at the centre of a solid 12 mm pole. Mark the centre **26 mm below the square top**. Secure the pole in a suitable cradle or drill vise, use eye protection and drill a centred **Ø6 mm through-hole** perpendicular to the pole. Deburr both ends. See [CCOHS drill press guidance](https://www.ccohs.ca/oshanswers/safety_haz/metalworking/drillpresses.html).
4. Insert the pole **41 mm** into the mast. The slot centre is 15 mm above the socket mouth. Align it with the hole and fit the printed socket key. Verify both barbs have opened. Recheck the fit if the mount rocks or requires force.

| Pole outside diameter | Straight bore | Socket key length | Printed mast height |
|---:|---:|---:|---:|
| 12 | 12.6 | 27 | 136 |
| 19.05 | 19.65 | 34.05 | 136 |
| 20 | 20.6 | 35 | 136 |
| 21 | 21.6 | 36 | 150 |
| 22 | 22.6 | 37 | 164 |
| 25.4 | 26.0 | 40.4 | 164 |
| 32 | 32.6 | 47 | 164 |

The mast grows by 14 mm per millimetre of pole diameter between 20 and 22 mm. Above 22 mm it stays at 164 mm. This keeps the wider socket below the blade sweep. The foot diameter is 12 mm larger than the pole. The stake and clamp always use the 20 mm mast and 35 mm socket key. Changing pole diameter only requires a new mast and its matching key.

## Set up the print

Start with dry PETG, a 0.4 mm nozzle, 0.20 mm layers and **supports off**. Keep bridge detection on. In the preview, look for each bridge to cross the short way between two walls. A brim around a tall part can improve adhesion.

| Part | Placement and checks |
|---|---|
| Swivel yoke | Stand on the end with the large round journal. Try five walls and 35% infill. Check the two pairs of tail slots at about 12.5 and 29.5 mm above the bed. The spans are 2.9 mm. At 48 mm, inspect the 4.4 mm bridge under the axle. Its underside is the running surface for the spindle tip. |
| Mast | Print upright on the wide socket. Allow 136–164 mm height. Use five walls, 35% infill and a 6 mm outer brim. Leave the bore open. Inspect the pitched slot roofs starting about 16.5 mm above the bed and 8 mm below the tip. |
| Ground stake | Stand the round plug on the bed with the blunt point up. Allow 178 mm height. Use the mast settings and a separate brim. The shoulder flares gradually into a matching conical seat in the mast. |
| Post clamp | Print the fixed jaw with its plug up and the separate jaw flat. Use five walls and 35% infill. Both fasteners should pass through freely. |
| Leaf or arrow tail | Lay the flat side down with the low ridge up. Keep the two rectangular holes clear. |
| Spacers and caps | Keep the bores vertical and the broad face of the cap on the bed. The middle 608 spacer has only about 26 mm² of bed contact. If it lifts, allow room for a small outer brim and trim it flush before use. Protect both narrow bearing contact faces. |
| Keys and optional printed axle | Keep the keys flat and the axle lengthwise on its flat. Use enough wall loops to fill the section. Twelve is a starting point. Check that the key splits stay open. On the axle, inspect the two short edges that cross its 2.9 mm slot about 0.75 mm above the bed. |

## Check the fit before running

1. Remove brim residue and loose strands. Reject a sagging spindle seat, cracked key or warped shaft. Keep the 3.2 mm flat on the spindle tip intact.
2. The pointed roof of the yoke hole is intentional. The lower circular arc locates the axle. For a 608 kit, check the smooth M8 bolt shank or printed 7.90 mm shaft in both bearings before fitting them to the hubs. Print the fit samples with your chosen material and profile.
3. Keep each cross key in the **rectangular part** of its slot. The pitched space above it in print orientation lets the roof close gradually. The key stem measures 4.3 × 2.4 mm and the clearance rectangle measures 4.9 × 2.9 mm. Verify that both barbs emerge and spring open.
4. For a stake, align the key holes while seating the two tapers by hand. Avoid hammering or forcing the key through a tight joint. The pole and clamp still use the same 41 mm insertion depth.
5. On the assembled post, turn the head through 360° by hand, then repeat with light side pressure. Check both rotors individually and together. Stop if anything catches, rubs, loosens or rocks. The tail can turn the head into the wind. Friction, shielding and wind direction affect whether it does.

## Fitting the printed shaft

Use the 8 mm axle with plain hubs and thrust sleeves. Its matching through-bore starts at 8.50 mm. Fit the smallest sample that spins freely in both colours. On a new double sunflower the gap starts at 12 mm. Existing designs keep their saved gap.

To reuse the steel kit's 608 parts, select **Use 608 bearings** and **Print 608 axle**. Build with the original spacing. Try the 7.90 mm shaft in both real bearings first. Each must slide freely over the full working length without rocking. Press only on the outer ring to seat each bearing in its hub. Place the 608 nose cap, front rotor, middle spacer, rear rotor, rear spacer and yoke on the shaft in order. With one rotor omit the middle spacer and rear rotor. Seat the spacers against the inner rings and check that seals remain clear.

For either printed shaft, squeeze the tips of the 13.6 mm key and slide it through the slot behind the yoke. Both tips must spring open. The key retains the stack without clamping it. Turn each rotor by hand. Stop for tight spots, seal contact, a loose stack, cracks or an inner ring sliding on a printed shaft. The 608 printed shaft is an experimental option for light supervised airflow. The tests cover nominal geometry only.

## What changed and how to check it

The WindCraft yoke and fixed clamp use 45° tangent roofs over their horizontal bolt holes. At a print height of 61.2 mm the yoke's straight axle passage still has a 3.62 mm opening across its crown. The two sides converge at 63.01 mm. The small swivel seat below it spans 4.4 mm, down from 6.2 mm.

On the mast, stake and fixed clamp the key slot roofs rise 1.1 mm per millimetre of inward travel. This avoids starting circular wall paths over the 4.9 mm slot. The plain printed axle has two lower bevels and retains its full 8 mm diameter in the direction of gravity.

Run `cargo test --offline --lib mount::tests` with the Rust dependencies cached. The hardware test compares quantities and part names in all twelve combinations of rotor count, axle and mount. For the independent mesh and layer checks, install the [test dependencies](../tests/requirements.txt) and run `python tests/mount/air.py` from the source directory.

The checks covered 216 assemblies, 53 distinct meshes, 1,042 part pairs and 2,004 motion and fit cases. A further 166 insertion checks paired each stake version with the other mast. Across 36 printable meshes, 3,713 horizontal sections sampled at 0.20 mm spacing gave 4,106 connected regions above the first layer. Every region overlapped the preceding section. The only growth beyond a 0.205 mm lateral allowance was at the four short bridge levels listed above. The check ignores differences of 0.001 mm² or less.

Run `python tests/mount/poles.py` for the pole sweep. It tested the geometry directly at 208 diameters, covering the whole range in 0.1 mm steps plus seven extra fractional sizes. The minimum static distance from the mast to the 240 mm rotor envelope was 8.5 mm. The circular pole retained at least 0.27 mm of radial clearance after allowing for the faceted bore. The estimated socket wall stayed above 2.19 mm away from the intentional key openings. At 32 mm pole diameter the conical roof rises 18.1 mm over a 16.3 mm radius. Seventeen sizes also passed 2,659 insertion checks and 12,750 horizontal sections at 0.20 mm spacing.

These are geometry checks. They cannot establish adhesion, bead placement, bridge sag, pole strength, anchorage or outdoor service life. Inspect the actual sliced paths and dry-fit the printed parts before use.
