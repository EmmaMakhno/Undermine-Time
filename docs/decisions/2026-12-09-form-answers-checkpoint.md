# Owner answers to the question form, checkpoint of 2026-12-09

Partial: the owner will answer the remaining questions later. The last line restores these answers when pasted into "Paste answers back" on `docs/questions-form.html`.

Each entry: question code, index of the chosen option (0 = A, the recommended option; 4 = own answer), own answer, notes.

## TD-01

- Option index: 4
- Own answer:

its should extend one square beyond the perimeter all the way around. and there should be no tiles supporting the surface soil below the buildings height number in depth. So for example a 2 story building would collapse once all the soil under it was excavated except the surface-most 2 layers .  like if you left a single column all the way to solid in the center of underneath building but had undermined all the rest you could use an explosive just on that column to collapse the whole thing and save explosives. it would be nice if the column left would hold it up but if even a single square of that was removed and left a gap it would collapse and the squares from the column that werent removed would fill in the space as the building collapsed like real world where matter doesnt just disappear.

- Notes:

and towers could be exception where unless they collapse all the way to the top being below grade, in which case they are destroyed, they could just fall down and be lower but still active. but take 14.285% damage per level they fall


## TD-02

- Option index: 0

## TD-03

- Option index: 4
- Own answer:

B. but being undermined doesnt show up as structural damage, its not observable until collapse unless the other person is seeing it underground. but it doesnt show up as buuilding damage as that would make the undermine surprise element broken obviously


## TD-04

- Option index: 4
- Own answer:

Rubble keeps a record of what it was made of. A recycle order mines it and returns 63% of its stone and metal. there is no such thing as spoil its just soil which is the same when dug and moved anywhere . rubble can be scavenged.  rubble from walls and towers makes graphic change to the soil square into rubble   and its then mineable but can also just be built on again, if its mined no volume is changed it just switches back to being soil square graphically and characteristically.


## TD-05

- Option index: 4
- Own answer:

units can fall one whole space without damage. the underground can be mined without succumbing to angle of repose collapse but it costs 1 timber per square
Anisotropic Golden Scale	1 : 1 (\(h = \frac{1}{\phi}w\))	31.72°	Matches dry sand (32°) and ties directly into Golden Ratio movement formulas.

- Notes:

Slope movement mechanics and empirical soil angles of repose unify on a standard square grid by decoupling vertical elevation scale from horizontal cell width while governing traversal speeds with Golden Ratio harmonic multipliers.
This synthesis consolidates the kinematic math, geotechnical benchmarks, grid geometry, and runtime architecture into a single implementation specification.

1. Kinematic Speed & Golden Ratio Multipliers

Over equal uphill and downhill distances, net traversal speed follows the harmonic mean (\(\frac{2v_{\text{up}}v_{\text{down}}}{v_{\text{up}}+v_{\text{down}}}\)) rather than the arithmetic mean because units spend more time ascending than descending.
• Asymmetric Parity Formula: To match a flat-ground speed of \(2.0\text{ cells/s}\), the downhill multiplier must satisfy \(M_{\text{down}} = \frac{M_{\text{up}}}{2M_{\text{up}} - 1}\). At or below \(M_{\text{up}} = 0.50\), flat-speed parity becomes mathematically impossible.
• Golden Ratio Conjugate Penalty (\(1 - \frac{1}{\phi}\)): Applying a symmetric offset of \(\pm \frac{1}{\phi }\) (\(\pm 61.80\%\)) yields \(M_{\text{up}} = \frac{1}{\phi^2} \approx \mathbf{38.20\%}\) (\(0.764\text{ cells/s}\)) and \(M_{\text{down}} = \phi \approx \mathbf{161.80\%}\) (\(3.236\text{ cells/s}\)), producing a net speed ratio of exactly \(\frac{1}{\phi} \approx \mathbf{61.80\%}\) (\(1.236\text{ cells/s}\)).
• Golden Reciprocal Balance (\(M_{\text{up}} \cdot M_{\text{down}} = 1\)): Setting \(M_{\text{up}} = \frac{1}{\phi} \approx \mathbf{61.80\%}\) (\(1.236\text{ cells/s}\)) and \(M_{\text{down}} = \phi \approx \mathbf{161.80\%}\) (\(3.236\text{ cells/s}\)) produces a net speed ratio of \(\frac{2}{\sqrt{5}} \approx \mathbf{89.44\%}\) (\(1.789\text{ cells/s}\)), delivering a 10.56% net traversal penalty with clean reciprocal constants.

Slope Model	Uphill Multiplier	Downhill Multiplier	Net Speed Ratio	Net Speed (Base 2.0)	Gameplay Role
Baseline Symmetric (±10%)	90.00% (\(1.80\text{ c/s}\))	110.00% (\(2.20\text{ c/s}\))	99.00%	\(1.980\text{ cells/s}\)	Negligible hill penalty (-1.00%).
Golden Reciprocal	\(\frac{1}{\phi} \approx 61.80\%\) (\(1.24\text{ c/s}\))	\(\phi \approx 161.80\%\) (\(3.24\text{ c/s}\))	\(\frac{2}{\sqrt{5}} \approx 89.44\%\)	\(1.789\text{ cells/s}\)	Balanced tactical penalty (-10.56%).
Circle-to-Square	\(53.67\%\) (\(1.07\text{ c/s}\))	\(146.33\%\) (\(2.93\text{ c/s}\))	\(\frac{\pi}{4} \approx 78.54\%\)	\(1.571\text{ cells/s}\)	Heavy ridge chokepoint (-21.46%).
Golden Conjugate	\(\frac{1}{\phi^2} \approx 38.20\%\) (\(0.76\text{ c/s}\))	\(\phi \approx 161.80\%\) (\(3.24\text{ c/s}\))	\(\frac{1}{\phi} \approx 61.80\%\)	\(1.236\text{ cells/s}\)	Severe mountainous terrain (-38.20%).


2. Empirical Angle of Repose Benchmarks. 
Anisotropic Golden Scale	1 : 1 (\(h = \frac{1}{\phi}w\))	31.72°	Matches dry sand (32°) and ties directly into Golden Ratio movement formulas.

3. Coherent Square-Grid Geometry (Anisotropic Scaling)

Rather than building multi-tile ramps that complicate pathfinding, decouple the vertical elevation unit (\(h\)) from the horizontal cell width (\(w\)) so every 1-level-per-cell transition matches the target angle \(\theta = \arctan(\frac{h}{w})\):
• 2:3 Rational Scale (Recommended): Setting \(h = \frac{2}{3}w\) places every 1:1 grid slope at \(\arctan(2/3) = \mathbf{33.69^\circ}\)—within 0.31° of the 34° dry sand standard—while aligning every 3 vertical elevation levels to exactly 2 horizontal cell widths for clean architectural geometry.
• Golden Scale: Setting \(h = \frac{1}{\phi}w \approx 0.618w\) yields \(\mathbf{31.72}^{\mathbf{\circ }}\) (matching rounded desert sand) and shares the exact \(\frac{1}{\phi }\) constant used in the movement multipliers.

4. Dynamic Soil Piling & Runtime Performance

• Zero Static Overhead: Anisotropic scaling is a coordinate transform (worldZ = gridZ * 0.6667f). Pathfinding evaluates integer coordinates (x, y, z) and height deltas (abs(z1 - z2) <= 1), while movement speed queries precomputed lookup constants without runtime trigonometry.
• Isotropic Pile Relaxation: To prevent diamond-shaped pyramids during dynamic soil dumping, evaluate all 8 neighbors using integer thresholds: topple 1 soil unit to cardinal neighbors when \(\Delta z > 1\) and to diagonal neighbors when \(\Delta z > 2\) (approximating \(\sqrt{2}\)).
• Bounded Avalanche Processing: Push modified cells into a dirty queue and process a fixed cap (e.g., 500–1,000 topples per frame) so massive collapses cascade smoothly across frames with flat CPU usage.


## UC-01

- Option index: 4
- Own answer:

yes lets keep symmetry rule but we need to make sure the DPS is slow enough in game to make battles fun and not just end in 10 seconds which is quick if unit build time is long. so these number may need to be tweaked


## UC-02

- Option index: 4
- Own answer:

damage is in discrete hits. speed of hits needs to be tweaked to make battles last reasonable amount of time for fun maximization.


## UC-03

- Option index: 4
- Own answer:

An idle soldier attacks enemies in its range; it picks the one it beats with the most hit points kept thats closest, then to the next same and so on. it will chase any distance within ZOC but no farther than starting LOS outside ZOC


## UC-04

- Option index: 0
- Notes:

we may move to size based passing and blocking and cell occupancy later with larger units


## UC-05

- Option index: 4
- Own answer:

height counts from the ground the unit is standing on in relation to the ground below it. a unit in a cavern standing on -5 sees with the bonus further over -6 and -7 for example.  a +6 doesnt have any bonus past a +7 directly in front of it, do you understand. this is how real world vision works with occlusion and LOS fro higher.


## UC-06

- Option index: 4
- Own answer:

selectable breach mode and ladder mode. when selecting a group with multiple siege brutes and you click a wall to attack or go over  a screen comes up with list of brutes in the group so you can conveniently pick whether they attack or ladder so they can show up and each do their own thing like have one make ladder and 3 attack walll and then you can send some other ones over the wall and attack it from both sides to double breach speed since that would allow 3 attackers on the same spot 3 on each side,


## UC-07

- Option index: 4
- Own answer:

workers have 100 hp and whatever the highest attack amount is that makes them lose to every other unit 1v1, spies have 100 hp but 50% resistance to everything except other spies until we get better number for gameplay


## WA-01

- Option index: 4
- Own answer:

water only fills to water level of its source, i don't understand "half a level deep", i was imagining water depth quantized to the square level. its a weapon that only shuts down buildings if it covers them completely . and lets make it 50% damage instead of 20%. yes berms matter and are strategic .


## WA-02

- Option index: 4
- Own answer:

a channel is just what it is in real life. a ditch full of water thats navigable so any squares full of water have the navigable property, a channel is basically any waterway especially if its dug one square wide and however many squares long for strategic transport.


## WT-01

- Option index: 0

## WT-02

- Option index: 4
- Own answer:

teh ZOC is measured by the space between walls and city center a hole in the wall means there is no ZOC in the cells between there and the other therefore no ZOC so i dont know what is hard about that , seems empirical and compuationally simple


## WT-03

- Option index: 0

## WT-04

- Option index: 0

## WT-05

- Option index: 4
- Own answer:

Cost increases per unit of depth underground from starting surface its built on. same as height.


## WT-06

- Option index: 4
- Own answer:

the time divides by the number of workers. in addition to that worked on squares next to for example a damaged wall can also work on that wall so 3 people can repair one square of wall just like 3 units can attack a single wall square.  this is relevant to wall repair primarily but basically the diagonal squares are positions that workers and attack units can reach from.


## Machine-readable copy

STATE: eyJ2IjoyLCJ0IjoxNzk2NzgwNjkwNzAyLCJhIjp7IlRELTAxIjpbNCwiaXRzIHNob3VsZCBleHRlbmQgb25lIHNxdWFyZSBiZXlvbmQgdGhlIHBlcmltZXRlciBhbGwgdGhlIHdheSBhcm91bmQuIGFuZCB0aGVyZSBzaG91bGQgYmUgbm8gdGlsZXMgc3VwcG9ydGluZyB0aGUgc3VyZmFjZSBzb2lsIGJlbG93IHRoZSBidWlsZGluZ3MgaGVpZ2h0IG51bWJlciBpbiBkZXB0aC4gU28gZm9yIGV4YW1wbGUgYSAyIHN0b3J5IGJ1aWxkaW5nIHdvdWxkIGNvbGxhcHNlIG9uY2UgYWxsIHRoZSBzb2lsIHVuZGVyIGl0IHdhcyBleGNhdmF0ZWQgZXhjZXB0IHRoZSBzdXJmYWNlLW1vc3QgMiBsYXllcnMgLiAgbGlrZSBpZiB5b3UgbGVmdCBhIHNpbmdsZSBjb2x1bW4gYWxsIHRoZSB3YXkgdG8gc29saWQgaW4gdGhlIGNlbnRlciBvZiB1bmRlcm5lYXRoIGJ1aWxkaW5nIGJ1dCBoYWQgdW5kZXJtaW5lZCBhbGwgdGhlIHJlc3QgeW91IGNvdWxkIHVzZSBhbiBleHBsb3NpdmUganVzdCBvbiB0aGF0IGNvbHVtbiB0byBjb2xsYXBzZSB0aGUgd2hvbGUgdGhpbmcgYW5kIHNhdmUgZXhwbG9zaXZlcy4gaXQgd291bGQgYmUgbmljZSBpZiB0aGUgY29sdW1uIGxlZnQgd291bGQgaG9sZCBpdCB1cCBidXQgaWYgZXZlbiBhIHNpbmdsZSBzcXVhcmUgb2YgdGhhdCB3YXMgcmVtb3ZlZCBhbmQgbGVmdCBhIGdhcCBpdCB3b3VsZCBjb2xsYXBzZSBhbmQgdGhlIHNxdWFyZXMgZnJvbSB0aGUgY29sdW1uIHRoYXQgd2VyZW50IHJlbW92ZWQgd291bGQgZmlsbCBpbiB0aGUgc3BhY2UgYXMgdGhlIGJ1aWxkaW5nIGNvbGxhcHNlZCBsaWtlIHJlYWwgd29ybGQgd2hlcmUgbWF0dGVyIGRvZXNudCBqdXN0IGRpc2FwcGVhci4iLCIgYW5kIHRvd2VycyBjb3VsZCBiZSBleGNlcHRpb24gd2hlcmUgdW5sZXNzIHRoZXkgY29sbGFwc2UgYWxsIHRoZSB3YXkgdG8gdGhlIHRvcCBiZWluZyBiZWxvdyBncmFkZSwgaW4gd2hpY2ggY2FzZSB0aGV5IGFyZSBkZXN0cm95ZWQsIHRoZXkgY291bGQganVzdCBmYWxsIGRvd24gYW5kIGJlIGxvd2VyIGJ1dCBzdGlsbCBhY3RpdmUuIGJ1dCB0YWtlIDE0LjI4NSUgZGFtYWdlIHBlciBsZXZlbCB0aGV5IGZhbGwiXSwiVEQtMDIiOlswXSwiVEQtMDMiOls0LCJCLiBidXQgYmVpbmcgdW5kZXJtaW5lZCBkb2VzbnQgc2hvdyB1cCBhcyBzdHJ1Y3R1cmFsIGRhbWFnZSwgaXRzIG5vdCBvYnNlcnZhYmxlIHVudGlsIGNvbGxhcHNlIHVubGVzcyB0aGUgb3RoZXIgcGVyc29uIGlzIHNlZWluZyBpdCB1bmRlcmdyb3VuZC4gYnV0IGl0IGRvZXNudCBzaG93IHVwIGFzIGJ1dWlsZGluZyBkYW1hZ2UgYXMgdGhhdCB3b3VsZCBtYWtlIHRoZSB1bmRlcm1pbmUgc3VycHJpc2UgZWxlbWVudCBicm9rZW4gb2J2aW91c2x5Il0sIlRELTA0IjpbNCwiUnViYmxlIGtlZXBzIGEgcmVjb3JkIG9mIHdoYXQgaXQgd2FzIG1hZGUgb2YuIEEgcmVjeWNsZSBvcmRlciBtaW5lcyBpdCBhbmQgcmV0dXJucyA2MyUgb2YgaXRzIHN0b25lIGFuZCBtZXRhbC4gdGhlcmUgaXMgbm8gc3VjaCB0aGluZyBhcyBzcG9pbCBpdHMganVzdCBzb2lsIHdoaWNoIGlzIHRoZSBzYW1lIHdoZW4gZHVnIGFuZCBtb3ZlZCBhbnl3aGVyZSAuIHJ1YmJsZSBjYW4gYmUgc2NhdmVuZ2VkLiAgcnViYmxlIGZyb20gd2FsbHMgYW5kIHRvd2VycyBtYWtlcyBncmFwaGljIGNoYW5nZSB0byB0aGUgc29pbCBzcXVhcmUgaW50byBydWJibGUgICBhbmQgaXRzIHRoZW4gbWluZWFibGUgYnV0IGNhbiBhbHNvIGp1c3QgYmUgYnVpbHQgb24gYWdhaW4sIGlmIGl0cyBtaW5lZCBubyB2b2x1bWUgaXMgY2hhbmdlZCBpdCBqdXN0IHN3aXRjaGVzIGJhY2sgdG8gYmVpbmcgc29pbCBzcXVhcmUgZ3JhcGhpY2FsbHkgYW5kIGNoYXJhY3RlcmlzdGljYWxseS4iXSwiVEQtMDUiOls0LCIgdW5pdHMgY2FuIGZhbGwgb25lIHdob2xlIHNwYWNlIHdpdGhvdXQgZGFtYWdlLiB0aGUgdW5kZXJncm91bmQgY2FuIGJlIG1pbmVkIHdpdGhvdXQgc3VjY3VtYmluZyB0byBhbmdsZSBvZiByZXBvc2UgY29sbGFwc2UgYnV0IGl0IGNvc3RzIDEgdGltYmVyIHBlciBzcXVhcmVcbkFuaXNvdHJvcGljIEdvbGRlbiBTY2FsZVx0MSA6IDEgKFxcKGggPSBcXGZyYWN7MX17XFxwaGl9d1xcKSlcdDMxLjcywrBcdE1hdGNoZXMgZHJ5IHNhbmQgKDMywrApIGFuZCB0aWVzIGRpcmVjdGx5IGludG8gR29sZGVuIFJhdGlvIG1vdmVtZW50IGZvcm11bGFzLlxuIiwiU2xvcGUgbW92ZW1lbnQgbWVjaGFuaWNzIGFuZCBlbXBpcmljYWwgc29pbCBhbmdsZXMgb2YgcmVwb3NlIHVuaWZ5IG9uIGEgc3RhbmRhcmQgc3F1YXJlIGdyaWQgYnkgZGVjb3VwbGluZyB2ZXJ0aWNhbCBlbGV2YXRpb24gc2NhbGUgZnJvbSBob3Jpem9udGFsIGNlbGwgd2lkdGggd2hpbGUgZ292ZXJuaW5nIHRyYXZlcnNhbCBzcGVlZHMgd2l0aCBHb2xkZW4gUmF0aW8gaGFybW9uaWMgbXVsdGlwbGllcnMuXG5UaGlzIHN5bnRoZXNpcyBjb25zb2xpZGF0ZXMgdGhlIGtpbmVtYXRpYyBtYXRoLCBnZW90ZWNobmljYWwgYmVuY2htYXJrcywgZ3JpZCBnZW9tZXRyeSwgYW5kIHJ1bnRpbWUgYXJjaGl0ZWN0dXJlIGludG8gYSBzaW5nbGUgaW1wbGVtZW50YXRpb24gc3BlY2lmaWNhdGlvbi5cblxuMS4gS2luZW1hdGljIFNwZWVkICYgR29sZGVuIFJhdGlvIE11bHRpcGxpZXJzXG5cbk92ZXIgZXF1YWwgdXBoaWxsIGFuZCBkb3duaGlsbCBkaXN0YW5jZXMsIG5ldCB0cmF2ZXJzYWwgc3BlZWQgZm9sbG93cyB0aGUgaGFybW9uaWMgbWVhbiAoXFwoXFxmcmFjezJ2X3tcXHRleHR7dXB9fXZfe1xcdGV4dHtkb3dufX19e3Zfe1xcdGV4dHt1cH19K3Zfe1xcdGV4dHtkb3dufX19XFwpKSByYXRoZXIgdGhhbiB0aGUgYXJpdGhtZXRpYyBtZWFuIGJlY2F1c2UgdW5pdHMgc3BlbmQgbW9yZSB0aW1lIGFzY2VuZGluZyB0aGFuIGRlc2NlbmRpbmcuXG7igKIgQXN5bW1ldHJpYyBQYXJpdHkgRm9ybXVsYTogVG8gbWF0Y2ggYSBmbGF0LWdyb3VuZCBzcGVlZCBvZiBcXCgyLjBcXHRleHR7IGNlbGxzL3N9XFwpLCB0aGUgZG93bmhpbGwgbXVsdGlwbGllciBtdXN0IHNhdGlzZnkgXFwoTV97XFx0ZXh0e2Rvd259fSA9IFxcZnJhY3tNX3tcXHRleHR7dXB9fX17Mk1fe1xcdGV4dHt1cH19IC0gMX1cXCkuIEF0IG9yIGJlbG93IFxcKE1fe1xcdGV4dHt1cH19ID0gMC41MFxcKSwgZmxhdC1zcGVlZCBwYXJpdHkgYmVjb21lcyBtYXRoZW1hdGljYWxseSBpbXBvc3NpYmxlLlxu4oCiIEdvbGRlbiBSYXRpbyBDb25qdWdhdGUgUGVuYWx0eSAoXFwoMSAtIFxcZnJhY3sxfXtcXHBoaX1cXCkpOiBBcHBseWluZyBhIHN5bW1ldHJpYyBvZmZzZXQgb2YgXFwoXFxwbSBcXGZyYWN7MX17XFxwaGkgfVxcKSAoXFwoXFxwbSA2MS44MFxcJVxcKSkgeWllbGRzIFxcKE1fe1xcdGV4dHt1cH19ID0gXFxmcmFjezF9e1xccGhpXjJ9IFxcYXBwcm94IFxcbWF0aGJmezM4LjIwXFwlfVxcKSAoXFwoMC43NjRcXHRleHR7IGNlbGxzL3N9XFwpKSBhbmQgXFwoTV97XFx0ZXh0e2Rvd259fSA9IFxccGhpIFxcYXBwcm94IFxcbWF0aGJmezE2MS44MFxcJX1cXCkgKFxcKDMuMjM2XFx0ZXh0eyBjZWxscy9zfVxcKSksIHByb2R1Y2luZyBhIG5ldCBzcGVlZCByYXRpbyBvZiBleGFjdGx5IFxcKFxcZnJhY3sxfXtcXHBoaX0gXFxhcHByb3ggXFxtYXRoYmZ7NjEuODBcXCV9XFwpIChcXCgxLjIzNlxcdGV4dHsgY2VsbHMvc31cXCkpLlxu4oCiIEdvbGRlbiBSZWNpcHJvY2FsIEJhbGFuY2UgKFxcKE1fe1xcdGV4dHt1cH19IFxcY2RvdCBNX3tcXHRleHR7ZG93bn19ID0gMVxcKSk6IFNldHRpbmcgXFwoTV97XFx0ZXh0e3VwfX0gPSBcXGZyYWN7MX17XFxwaGl9IFxcYXBwcm94IFxcbWF0aGJmezYxLjgwXFwlfVxcKSAoXFwoMS4yMzZcXHRleHR7IGNlbGxzL3N9XFwpKSBhbmQgXFwoTV97XFx0ZXh0e2Rvd259fSA9IFxccGhpIFxcYXBwcm94IFxcbWF0aGJmezE2MS44MFxcJX1cXCkgKFxcKDMuMjM2XFx0ZXh0eyBjZWxscy9zfVxcKSkgcHJvZHVjZXMgYSBuZXQgc3BlZWQgcmF0aW8gb2YgXFwoXFxmcmFjezJ9e1xcc3FydHs1fX0gXFxhcHByb3ggXFxtYXRoYmZ7ODkuNDRcXCV9XFwpIChcXCgxLjc4OVxcdGV4dHsgY2VsbHMvc31cXCkpLCBkZWxpdmVyaW5nIGEgMTAuNTYlIG5ldCB0cmF2ZXJzYWwgcGVuYWx0eSB3aXRoIGNsZWFuIHJlY2lwcm9jYWwgY29uc3RhbnRzLlxuXG5TbG9wZSBNb2RlbFx0VXBoaWxsIE11bHRpcGxpZXJcdERvd25oaWxsIE11bHRpcGxpZXJcdE5ldCBTcGVlZCBSYXRpb1x0TmV0IFNwZWVkIChCYXNlIDIuMClcdEdhbWVwbGF5IFJvbGVcbkJhc2VsaW5lIFN5bW1ldHJpYyAowrExMCUpXHQ5MC4wMCUgKFxcKDEuODBcXHRleHR7IGMvc31cXCkpXHQxMTAuMDAlIChcXCgyLjIwXFx0ZXh0eyBjL3N9XFwpKVx0OTkuMDAlXHRcXCgxLjk4MFxcdGV4dHsgY2VsbHMvc31cXClcdE5lZ2xpZ2libGUgaGlsbCBwZW5hbHR5ICgtMS4wMCUpLlxuR29sZGVuIFJlY2lwcm9jYWxcdFxcKFxcZnJhY3sxfXtcXHBoaX0gXFxhcHByb3ggNjEuODBcXCVcXCkgKFxcKDEuMjRcXHRleHR7IGMvc31cXCkpXHRcXChcXHBoaSBcXGFwcHJveCAxNjEuODBcXCVcXCkgKFxcKDMuMjRcXHRleHR7IGMvc31cXCkpXHRcXChcXGZyYWN7Mn17XFxzcXJ0ezV9fSBcXGFwcHJveCA4OS40NFxcJVxcKVx0XFwoMS43ODlcXHRleHR7IGNlbGxzL3N9XFwpXHRCYWxhbmNlZCB0YWN0aWNhbCBwZW5hbHR5ICgtMTAuNTYlKS5cbkNpcmNsZS10by1TcXVhcmVcdFxcKDUzLjY3XFwlXFwpIChcXCgxLjA3XFx0ZXh0eyBjL3N9XFwpKVx0XFwoMTQ2LjMzXFwlXFwpIChcXCgyLjkzXFx0ZXh0eyBjL3N9XFwpKVx0XFwoXFxmcmFje1xccGl9ezR9IFxcYXBwcm94IDc4LjU0XFwlXFwpXHRcXCgxLjU3MVxcdGV4dHsgY2VsbHMvc31cXClcdEhlYXZ5IHJpZGdlIGNob2tlcG9pbnQgKC0yMS40NiUpLlxuR29sZGVuIENvbmp1Z2F0ZVx0XFwoXFxmcmFjezF9e1xccGhpXjJ9IFxcYXBwcm94IDM4LjIwXFwlXFwpIChcXCgwLjc2XFx0ZXh0eyBjL3N9XFwpKVx0XFwoXFxwaGkgXFxhcHByb3ggMTYxLjgwXFwlXFwpIChcXCgzLjI0XFx0ZXh0eyBjL3N9XFwpKVx0XFwoXFxmcmFjezF9e1xccGhpfSBcXGFwcHJveCA2MS44MFxcJVxcKVx0XFwoMS4yMzZcXHRleHR7IGNlbGxzL3N9XFwpXHRTZXZlcmUgbW91bnRhaW5vdXMgdGVycmFpbiAoLTM4LjIwJSkuXG5cblxuMi4gRW1waXJpY2FsIEFuZ2xlIG9mIFJlcG9zZSBCZW5jaG1hcmtzLiBcbkFuaXNvdHJvcGljIEdvbGRlbiBTY2FsZVx0MSA6IDEgKFxcKGggPSBcXGZyYWN7MX17XFxwaGl9d1xcKSlcdDMxLjcywrBcdE1hdGNoZXMgZHJ5IHNhbmQgKDMywrApIGFuZCB0aWVzIGRpcmVjdGx5IGludG8gR29sZGVuIFJhdGlvIG1vdmVtZW50IGZvcm11bGFzLlxuXG4zLiBDb2hlcmVudCBTcXVhcmUtR3JpZCBHZW9tZXRyeSAoQW5pc290cm9waWMgU2NhbGluZylcblxuUmF0aGVyIHRoYW4gYnVpbGRpbmcgbXVsdGktdGlsZSByYW1wcyB0aGF0IGNvbXBsaWNhdGUgcGF0aGZpbmRpbmcsIGRlY291cGxlIHRoZSB2ZXJ0aWNhbCBlbGV2YXRpb24gdW5pdCAoXFwoaFxcKSkgZnJvbSB0aGUgaG9yaXpvbnRhbCBjZWxsIHdpZHRoIChcXCh3XFwpKSBzbyBldmVyeSAxLWxldmVsLXBlci1jZWxsIHRyYW5zaXRpb24gbWF0Y2hlcyB0aGUgdGFyZ2V0IGFuZ2xlIFxcKFxcdGhldGEgPSBcXGFyY3RhbihcXGZyYWN7aH17d30pXFwpOlxu4oCiIDI6MyBSYXRpb25hbCBTY2FsZSAoUmVjb21tZW5kZWQpOiBTZXR0aW5nIFxcKGggPSBcXGZyYWN7Mn17M313XFwpIHBsYWNlcyBldmVyeSAxOjEgZ3JpZCBzbG9wZSBhdCBcXChcXGFyY3RhbigyLzMpID0gXFxtYXRoYmZ7MzMuNjleXFxjaXJjfVxcKeKAlHdpdGhpbiAwLjMxwrAgb2YgdGhlIDM0wrAgZHJ5IHNhbmQgc3RhbmRhcmTigJR3aGlsZSBhbGlnbmluZyBldmVyeSAzIHZlcnRpY2FsIGVsZXZhdGlvbiBsZXZlbHMgdG8gZXhhY3RseSAyIGhvcml6b250YWwgY2VsbCB3aWR0aHMgZm9yIGNsZWFuIGFyY2hpdGVjdHVyYWwgZ2VvbWV0cnkuXG7igKIgR29sZGVuIFNjYWxlOiBTZXR0aW5nIFxcKGggPSBcXGZyYWN7MX17XFxwaGl9dyBcXGFwcHJveCAwLjYxOHdcXCkgeWllbGRzIFxcKFxcbWF0aGJmezMxLjcyfV57XFxtYXRoYmZ7XFxjaXJjIH19XFwpIChtYXRjaGluZyByb3VuZGVkIGRlc2VydCBzYW5kKSBhbmQgc2hhcmVzIHRoZSBleGFjdCBcXChcXGZyYWN7MX17XFxwaGkgfVxcKSBjb25zdGFudCB1c2VkIGluIHRoZSBtb3ZlbWVudCBtdWx0aXBsaWVycy5cblxuNC4gRHluYW1pYyBTb2lsIFBpbGluZyAmIFJ1bnRpbWUgUGVyZm9ybWFuY2Vcblxu4oCiIFplcm8gU3RhdGljIE92ZXJoZWFkOiBBbmlzb3Ryb3BpYyBzY2FsaW5nIGlzIGEgY29vcmRpbmF0ZSB0cmFuc2Zvcm0gKHdvcmxkWiA9IGdyaWRaICogMC42NjY3ZikuIFBhdGhmaW5kaW5nIGV2YWx1YXRlcyBpbnRlZ2VyIGNvb3JkaW5hdGVzICh4LCB5LCB6KSBhbmQgaGVpZ2h0IGRlbHRhcyAoYWJzKHoxIC0gejIpIDw9IDEpLCB3aGlsZSBtb3ZlbWVudCBzcGVlZCBxdWVyaWVzIHByZWNvbXB1dGVkIGxvb2t1cCBjb25zdGFudHMgd2l0aG91dCBydW50aW1lIHRyaWdvbm9tZXRyeS5cbuKAoiBJc290cm9waWMgUGlsZSBSZWxheGF0aW9uOiBUbyBwcmV2ZW50IGRpYW1vbmQtc2hhcGVkIHB5cmFtaWRzIGR1cmluZyBkeW5hbWljIHNvaWwgZHVtcGluZywgZXZhbHVhdGUgYWxsIDggbmVpZ2hib3JzIHVzaW5nIGludGVnZXIgdGhyZXNob2xkczogdG9wcGxlIDEgc29pbCB1bml0IHRvIGNhcmRpbmFsIG5laWdoYm9ycyB3aGVuIFxcKFxcRGVsdGEgeiA-IDFcXCkgYW5kIHRvIGRpYWdvbmFsIG5laWdoYm9ycyB3aGVuIFxcKFxcRGVsdGEgeiA-IDJcXCkgKGFwcHJveGltYXRpbmcgXFwoXFxzcXJ0ezJ9XFwpKS5cbuKAoiBCb3VuZGVkIEF2YWxhbmNoZSBQcm9jZXNzaW5nOiBQdXNoIG1vZGlmaWVkIGNlbGxzIGludG8gYSBkaXJ0eSBxdWV1ZSBhbmQgcHJvY2VzcyBhIGZpeGVkIGNhcCAoZS5nLiwgNTAw4oCTMSwwMDAgdG9wcGxlcyBwZXIgZnJhbWUpIHNvIG1hc3NpdmUgY29sbGFwc2VzIGNhc2NhZGUgc21vb3RobHkgYWNyb3NzIGZyYW1lcyB3aXRoIGZsYXQgQ1BVIHVzYWdlLiJdLCJVQy0wMSI6WzQsInllcyBsZXRzIGtlZXAgc3ltbWV0cnkgcnVsZSBidXQgd2UgbmVlZCB0byBtYWtlIHN1cmUgdGhlIERQUyBpcyBzbG93IGVub3VnaCBpbiBnYW1lIHRvIG1ha2UgYmF0dGxlcyBmdW4gYW5kIG5vdCBqdXN0IGVuZCBpbiAxMCBzZWNvbmRzIHdoaWNoIGlzIHF1aWNrIGlmIHVuaXQgYnVpbGQgdGltZSBpcyBsb25nLiBzbyB0aGVzZSBudW1iZXIgbWF5IG5lZWQgdG8gYmUgdHdlYWtlZCAiXSwiVUMtMDIiOls0LCJkYW1hZ2UgaXMgaW4gZGlzY3JldGUgaGl0cy4gc3BlZWQgb2YgaGl0cyBuZWVkcyB0byBiZSB0d2Vha2VkIHRvIG1ha2UgYmF0dGxlcyBsYXN0IHJlYXNvbmFibGUgYW1vdW50IG9mIHRpbWUgZm9yIGZ1biBtYXhpbWl6YXRpb24uIl0sIlVDLTAzIjpbNCwiQW4gaWRsZSBzb2xkaWVyIGF0dGFja3MgZW5lbWllcyBpbiBpdHMgcmFuZ2U7IGl0IHBpY2tzIHRoZSBvbmUgaXQgYmVhdHMgd2l0aCB0aGUgbW9zdCBoaXQgcG9pbnRzIGtlcHQgdGhhdHMgY2xvc2VzdCwgdGhlbiB0byB0aGUgbmV4dCBzYW1lIGFuZCBzbyBvbi4gaXQgd2lsbCBjaGFzZSBhbnkgZGlzdGFuY2Ugd2l0aGluIFpPQyBidXQgbm8gZmFydGhlciB0aGFuIHN0YXJ0aW5nIExPUyBvdXRzaWRlIFpPQyAgIl0sIlVDLTA0IjpbMCwiIiwid2UgbWF5IG1vdmUgdG8gc2l6ZSBiYXNlZCBwYXNzaW5nIGFuZCBibG9ja2luZyBhbmQgY2VsbCBvY2N1cGFuY3kgbGF0ZXIgd2l0aCBsYXJnZXIgdW5pdHMiXSwiVUMtMDUiOls0LCJoZWlnaHQgY291bnRzIGZyb20gdGhlIGdyb3VuZCB0aGUgdW5pdCBpcyBzdGFuZGluZyBvbiBpbiByZWxhdGlvbiB0byB0aGUgZ3JvdW5kIGJlbG93IGl0LiBhIHVuaXQgaW4gYSBjYXZlcm4gc3RhbmRpbmcgb24gLTUgc2VlcyB3aXRoIHRoZSBib251cyBmdXJ0aGVyIG92ZXIgLTYgYW5kIC03IGZvciBleGFtcGxlLiAgYSArNiBkb2VzbnQgaGF2ZSBhbnkgYm9udXMgcGFzdCBhICs3IGRpcmVjdGx5IGluIGZyb250IG9mIGl0LCBkbyB5b3UgdW5kZXJzdGFuZC4gdGhpcyBpcyBob3cgcmVhbCB3b3JsZCB2aXNpb24gd29ya3Mgd2l0aCBvY2NsdXNpb24gYW5kIExPUyBmcm8gaGlnaGVyLiJdLCJVQy0wNiI6WzQsInNlbGVjdGFibGUgYnJlYWNoIG1vZGUgYW5kIGxhZGRlciBtb2RlLiB3aGVuIHNlbGVjdGluZyBhIGdyb3VwIHdpdGggbXVsdGlwbGUgc2llZ2UgYnJ1dGVzIGFuZCB5b3UgY2xpY2sgYSB3YWxsIHRvIGF0dGFjayBvciBnbyBvdmVyICBhIHNjcmVlbiBjb21lcyB1cCB3aXRoIGxpc3Qgb2YgYnJ1dGVzIGluIHRoZSBncm91cCBzbyB5b3UgY2FuIGNvbnZlbmllbnRseSBwaWNrIHdoZXRoZXIgdGhleSBhdHRhY2sgb3IgbGFkZGVyIHNvIHRoZXkgY2FuIHNob3cgdXAgYW5kIGVhY2ggZG8gdGhlaXIgb3duIHRoaW5nIGxpa2UgaGF2ZSBvbmUgbWFrZSBsYWRkZXIgYW5kIDMgYXR0YWNrIHdhbGxsIGFuZCB0aGVuIHlvdSBjYW4gc2VuZCBzb21lIG90aGVyIG9uZXMgb3ZlciB0aGUgd2FsbCBhbmQgYXR0YWNrIGl0IGZyb20gYm90aCBzaWRlcyB0byBkb3VibGUgYnJlYWNoIHNwZWVkIHNpbmNlIHRoYXQgd291bGQgYWxsb3cgMyBhdHRhY2tlcnMgb24gdGhlIHNhbWUgc3BvdCAzIG9uIGVhY2ggc2lkZSwiXSwiVUMtMDciOls0LCJ3b3JrZXJzIGhhdmUgMTAwIGhwIGFuZCB3aGF0ZXZlciB0aGUgaGlnaGVzdCBhdHRhY2sgYW1vdW50IGlzIHRoYXQgbWFrZXMgdGhlbSBsb3NlIHRvIGV2ZXJ5IG90aGVyIHVuaXQgMXYxLCBzcGllcyBoYXZlIDEwMCBocCBidXQgNTAlIHJlc2lzdGFuY2UgdG8gZXZlcnl0aGluZyBleGNlcHQgb3RoZXIgc3BpZXMgdW50aWwgd2UgZ2V0IGJldHRlciBudW1iZXIgZm9yIGdhbWVwbGF5Il0sIldBLTAxIjpbNCwid2F0ZXIgb25seSBmaWxscyB0byB3YXRlciBsZXZlbCBvZiBpdHMgc291cmNlLCBpIGRvbid0IHVuZGVyc3RhbmQgXCJoYWxmIGEgbGV2ZWwgZGVlcFwiLCBpIHdhcyBpbWFnaW5pbmcgd2F0ZXIgZGVwdGggcXVhbnRpemVkIHRvIHRoZSBzcXVhcmUgbGV2ZWwuIGl0cyBhIHdlYXBvbiB0aGF0IG9ubHkgc2h1dHMgZG93biBidWlsZGluZ3MgaWYgaXQgY292ZXJzIHRoZW0gY29tcGxldGVseSAuIGFuZCBsZXRzIG1ha2UgaXQgNTAlIGRhbWFnZSBpbnN0ZWFkIG9mIDIwJS4geWVzIGJlcm1zIG1hdHRlciBhbmQgYXJlIHN0cmF0ZWdpYyAuIl0sIldBLTAyIjpbNCwiYSBjaGFubmVsIGlzIGp1c3Qgd2hhdCBpdCBpcyBpbiByZWFsIGxpZmUuIGEgZGl0Y2ggZnVsbCBvZiB3YXRlciB0aGF0cyBuYXZpZ2FibGUgc28gYW55IHNxdWFyZXMgZnVsbCBvZiB3YXRlciBoYXZlIHRoZSBuYXZpZ2FibGUgcHJvcGVydHksIGEgY2hhbm5lbCBpcyBiYXNpY2FsbHkgYW55IHdhdGVyd2F5IGVzcGVjaWFsbHkgaWYgaXRzIGR1ZyBvbmUgc3F1YXJlIHdpZGUgYW5kIGhvd2V2ZXIgbWFueSBzcXVhcmVzIGxvbmcgZm9yIHN0cmF0ZWdpYyB0cmFuc3BvcnQuIl0sIldULTAxIjpbMF0sIldULTAyIjpbNCwidGVoIFpPQyBpcyBtZWFzdXJlZCBieSB0aGUgc3BhY2UgYmV0d2VlbiB3YWxscyBhbmQgY2l0eSBjZW50ZXIgYSBob2xlIGluIHRoZSB3YWxsIG1lYW5zIHRoZXJlIGlzIG5vIFpPQyBpbiB0aGUgY2VsbHMgYmV0d2VlbiB0aGVyZSBhbmQgdGhlIG90aGVyIHRoZXJlZm9yZSBubyBaT0Mgc28gaSBkb250IGtub3cgd2hhdCBpcyBoYXJkIGFib3V0IHRoYXQgLCBzZWVtcyBlbXBpcmljYWwgYW5kIGNvbXB1YXRpb25hbGx5IHNpbXBsZSJdLCJXVC0wMyI6WzBdLCJXVC0wNCI6WzBdLCJXVC0wNSI6WzQsIkNvc3QgaW5jcmVhc2VzIHBlciB1bml0IG9mIGRlcHRoIHVuZGVyZ3JvdW5kIGZyb20gc3RhcnRpbmcgc3VyZmFjZSBpdHMgYnVpbHQgb24uIHNhbWUgYXMgaGVpZ2h0LiJdLCJXVC0wNiI6WzQsInRoZSB0aW1lIGRpdmlkZXMgYnkgdGhlIG51bWJlciBvZiB3b3JrZXJzLiBpbiBhZGRpdGlvbiB0byB0aGF0IHdvcmtlZCBvbiBzcXVhcmVzIG5leHQgdG8gZm9yIGV4YW1wbGUgYSBkYW1hZ2VkIHdhbGwgY2FuIGFsc28gd29yayBvbiB0aGF0IHdhbGwgc28gMyBwZW9wbGUgY2FuIHJlcGFpciBvbmUgc3F1YXJlIG9mIHdhbGwganVzdCBsaWtlIDMgdW5pdHMgY2FuIGF0dGFjayBhIHNpbmdsZSB3YWxsIHNxdWFyZS4gIHRoaXMgaXMgcmVsZXZhbnQgdG8gd2FsbCByZXBhaXIgcHJpbWFyaWx5IGJ1dCBiYXNpY2FsbHkgdGhlIGRpYWdvbmFsIHNxdWFyZXMgYXJlIHBvc2l0aW9ucyB0aGF0IHdvcmtlcnMgYW5kIGF0dGFjayB1bml0cyBjYW4gcmVhY2ggZnJvbS4iXX19
