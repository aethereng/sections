# How the properties are computed

Every number that the library gives comes from a closed form in the section's dimensions. This page states each one, where it comes
from, and how near it is to the answer of the full theory where it is an approximation.

- [Axes and symbols](#axes-and-symbols)
- [Exact arithmetic, rounded once](#exact-arithmetic-rounded-once)
- [Area, centroid and second moments](#area-centroid-and-second-moments)
- [Elastic and plastic moduli](#elastic-and-plastic-moduli)
- [Torsion](#torsion)
- [Warping and the shear centre](#warping-and-the-shear-centre)
- [Shear areas](#shear-areas)
- [The angle](#the-angle)
- [Fibre moment and Wagner's coefficients](#fibre-moment-and-wagners-coefficients)
- [How near the closed forms are](#how-near-the-closed-forms-are)
- [What is left out](#what-is-left-out)
- [Sources](#sources)

## Axes and symbols

The axes are those of the Eurocodes for a cross-section. `y` runs along the width `b` and is the major axis of an I; `z` runs along the
depth `h`. Both pass through the centroid. A channel's web is on the side of −y with its flanges towards +y, and an angle's corner is at
the lower left. Lengths are in mm.

| Symbol | Meaning |
| --- | --- |
| $h, b$ | overall depth and width |
| $t_w, t_f, t$ | thickness of the web, of the flanges, of a uniform wall |
| $h_w = h - 2t_f$ | clear depth between the flanges |
| $r$ | root radius of an I or an angle; outside corner radius of a tube |
| $d, w, f, l$ | on the middle lines: length and area of the web, area of the walls across its ends, their outstand |

## Exact arithmetic, rounded once

A double is a rational number, $m \cdot 2^e$. The library holds each dimension as that rational and carries out $+, -, \times, \div$ without
rounding. Each property is then rounded to the nearest double, once. So the value does not depend on the order of the terms, on the
compiler or on the platform: the native library and the WebAssembly module give the same bits.

Four things are not rational numbers:

- $\pi$ and $\zeta(5)$ are taken with 51 digits;
- the exponential sum in a rectangle's torsion constant is taken in 256-bit fixed point, to within $2^{-238}$;
- the square roots in an angle's principal axes are taken in fixed point, to within $2^{-250}$;
- the direction of an angle's principal axes is an arctangent of the `libm` crate at one pinned version, as are the sines and cosines
  of an outline's points.

This settles the last digits. It says nothing about how well a formula describes a real section: that is the subject of
[How near the closed forms are](#how-near-the-closed-forms-are).

## Area, centroid and second moments

$$A = \int dA, \qquad I_y = \int z^2\,dA, \qquad I_z = \int y^2\,dA, \qquad I_{yz} = \int y z\,dA .$$

These are the exact integrals over the shape as it is described, fillets and rounded corners included. A lipped channel is the one
exception, below.

**The root fillet** of a rolled I is the square $r \times r$ in the corner less a quarter disc. With $e = \tfrac56 - \tfrac{\pi}{4}$ and
$q = 1 - \tfrac{\pi}{4}$, its area, the distance of its centroid from both faces, and its own second moment are

$$A_r = q\,r^2, \qquad c_r = \frac{e}{q}\,r \approx 0.223\,r, \qquad
I_r = \left(1 - \frac{5\pi}{16} - \frac{e^2}{q}\right) r^4 \approx 0.0075\,r^4 .$$

**The I section**, with $y_r = t_w/2 + c_r$ and $z_r = h/2 - t_f - c_r$:

$$A = 2 b t_f + h_w t_w + 4A_r$$

$$I_y = \frac{b h^3 - (b - t_w) h_w^3}{12} + 4\,(A_r z_r^2 + I_r), \qquad
I_z = \frac{t_f b^3}{6} + \frac{h_w t_w^3}{12} + 4\,(A_r y_r^2 + I_r)$$

**The channel** has the same $A$ and $I_y$ without fillets. Its centroid lies $\bar x$ from the back of the web:

$$\bar x = \frac{t_w^2 h_w/2 + b^2 t_f}{A}, \qquad I_z = \frac{h_w t_w^3 + 2 t_f b^3}{3} - A\,\bar x^2 .$$

**A rectangular tube** is the outer rectangle with its rounded corners less the inner one. The inside radius is $r - t$. A box built up
of plates has sharp corners.

**A round tube** has $A = \tfrac{\pi}{4}(d^2 - d_i^2)$ and $I = \tfrac{\pi}{64}(d^4 - d_i^4)$, with $d_i = d - 2t$.

**The lipped channel** is taken on its middle line with sharp corners ([what that leaves out](#what-is-left-out)):
a web $h - t$, two flanges $b - t$ and two lips $g - t/2$, each of thickness $t$. The names `A_gross`, `I_y_gross`, `I_z_gross` and
`W_el_y_gross` say that no part of a wall is left out for local buckling.

## Elastic and plastic moduli

The elastic modulus is the second moment over the distance to the furthest fibre, $W_{el,y} = I_y / z_{\max}$. For a channel bent about z
that is the farther of the web's back and the flange tips; for the lipped channel it is the middle line of the flange.

The plastic modulus is the sum of the first moments of the two halves of the area about the line that parts them. For an I,

$$W_{pl,y} = b t_f (h - t_f) + \frac{t_w h_w^2}{4} + 4 A_r z_r, \qquad
W_{pl,z} = \frac{t_f b^2}{2} + \frac{h_w t_w^2}{4} + 4 A_r y_r .$$

A channel bent about z is halved by a line in its web or in its flanges, whichever holds half of the area.

## Torsion

`I_T` is Saint-Venant's torsion constant: a uniform twist rate $\theta'$ takes the moment $G I_T \theta'$.

**Solid sections** have it exactly. A round bar has its polar moment, $\pi d^4/32$. A rectangle of sides $s \le l$ has Saint-Venant's series,

$$I_T = \frac{s^3 l}{3}\left[1 - \frac{192}{\pi^5}\,\frac{s}{l}\sum_{n\ \text{odd}} \frac{1}{n^5}\tanh\frac{n\pi l}{2s}\right],$$

taken as $\tfrac{31}{32}\zeta(5)$ less a sum of exponentials that converges in a few terms.

**Open sections with sharp corners** (a welded I, a channel, an angle without a root radius) take the walls apart,

$$I_T = \tfrac13 \sum l\,t^3 ,$$

with the flanges over their full width and the web between them. The junctions and the free ends are left out. The lipped channel takes
the same sum on its middle line.

**A rolled I** is stiffer where the web meets the flanges. The library takes the form of SCI publication P057, as the explanatory notes of
the SCI Blue Book state it:

$$I_T = \tfrac23\,b\,t_f^3 + \tfrac13 (h - 2t_f)\,t_w^3 + 2\alpha_1 D_1^4 - 0.42\,t_f^4$$

$$\alpha_1 = -0.042 + 0.2204\frac{t_w}{t_f} + 0.1355\frac{r}{t_f} - 0.0865\frac{r t_w}{t_f^2} - 0.0725\frac{t_w^2}{t_f^2}, \qquad
D_1 = \frac{(t_f + r)^2 + (r + 0.25\,t_w)\,t_w}{2r + t_f}$$

$D_1$ is the diameter of the circle that fits in the junction, and $\alpha_1$ is a fitted coefficient. A fit has a range. Far from the
proportions of a rolled section it even turns negative, so a shape is refused where its $t_w/t_f$ or $r/t_f$ is one that no rolled I of
the catalogue has.

**Closed sections** take Bredt's formula on the middle line of the wall,

$$I_T = \frac{4 A_m^2\,t}{p_m},$$

with $A_m$ the area inside that line and $p_m$ its length, its corners of radius $r - t/2$. A round tube has its polar moment, which is
exact.

## Warping and the shear centre

A thin open section that is twisted warps out of its plane. `I_w` measures how much it resists where that is held. It and the shear centre are
taken on the middle lines (Vlasov).

**An I** has its shear centre at the centroid and

$$I_w = \frac{I_z\,(h - t_f)^2}{4} .$$

**A channel**, with $a = h - t_f$ and $b' = b - t_w/2$, has its shear centre outside the web, $e$ from the web's middle line, and its centroid
$x_c$ inside:

$$e = \frac{3 t_f b'^2}{6 t_f b' + t_w a}, \qquad x_c = \frac{t_f b'^2}{2 t_f b' + t_w a}, \qquad y_o = e + x_c$$

$$I_w = \frac{t_f\,a^2 b'^3}{12}\;\frac{3 t_f b' + 2 t_w a}{6 t_f b' + t_w a}$$

`y_o` is a distance, and the shear centre lies towards −y: from the centroid it is the point $(-y_o, 0)$, for an angle $(-y_o, -z_o)$.

**A lipped channel** has the same quantities with its lips, on the widths $a = h - t$, $b' = b - t$ and $c = g - t/2$:

$$D = a^3 + 6a^2 b' + 6a^2 c - 12 a c^2 + 8c^3, \qquad e = \frac{b'\,(3a^2 b' + 6a^2 c - 8c^3)}{D}, \qquad x_c = \frac{b'\,(b' + 2c)}{a + 2b' + 2c}$$

$$I_w = \frac{a^2 b'^2 t}{12\,D}\left(2a^3 b' + 6a^3 c + 3a^2 b'^2 + 12a^2 b' c + 12a^2c^2 + 48 a b' c^2 + 8 a c^3 + 112\,b' c^3 + 48c^4\right)$$

**A rectangular tube** warps little, and a square one with an even wall not at all. `rhs_warping` gives it by Bredt's shear flow on the middle
line $b_m \times h_m$, $\; I_w = t\,b_m^2 h_m^2 (b_m - h_m)^2 / \big(24\,(b_m + h_m)\big)$. It is a call of its own and no property of the
section.

## Shear areas

The library gives two kinds of shear area. They answer different questions and must not be exchanged.

**`A_vy`, `A_vz`, `A_w`** are for a design check, where a shear resistance is wanted. `A_vz` is $h_w t_w$, the web between the flanges, and `A_vy` is
$2 b t_f$. For a rolled section, EN 1993-1-1 6.2.6(3) allows more than $h_w t_w$, because it counts the root fillets and a part of
the flanges: $A - 2bt_f + (t_w + 2r)\,t_f$ is 2,568 mm² for an IPE 300, where $h_w t_w$ is 1,978. For a rolled I, `A_vz` here is the least value that the clause
gives for $\eta = 1$. `A_w` is $h\,t_w$, the web by the overall depth, as AISC 360 takes it.

**`A_s_y`, `A_s_z`** are for the stiffness of a beam that deforms in shear (Timoshenko): a shear force $Q$ gives the strain $Q / (G A_s)$. They
come from the energy of the shear stresses,

$$A_s = \frac{Q^2}{\int \tau^2\,dA} ,$$

with $\tau$ the stress that balances the change of the bending stress along the beam, at Poisson's ratio 0 (Gruttmann and Wagner 2001).
At that ratio this equals Cowper's coefficient (1966), and no material constant enters.

- A rectangle has $\tfrac56 A$ and a round bar $\tfrac67 A$.
- A thin wall has a shear flow $q = \tau t$ along its middle line, and $A_s = Q^2 / \int (q^2/t)\,ds$.

One closed form covers a web with a wall across each of its ends: the I and the channel along z, and the tube along both axes.
With $d$ and $w$ the length and the area of the web, or of a tube's two webs together, $f$ the area of the walls across its ends, and
$l$ the length from the web to a wall's free end or to the axis of symmetry,

$$A_s = \frac{5\,w\,(w + 3f)^2\,d^2}{d^2\,(6w^2 + 30 f w + 45 f^2) + 60\,f w\,l^2} .$$

With no flanges this is $\tfrac56 w$. With heavy flanges it nears $w$, less what the flanges give away by carrying shear along their own
length: that is the term in $l^2$.

| Section | Along y | Along z |
| --- | --- | --- |
| I | $\tfrac56 \cdot 2 b t_f$: the web is on the axis and carries none | the form above |
| Channel | the same integral, the web carrying a part | the form above |
| Rectangular tube | the form above, the walls exchanged | the form above |
| Round tube | $\tfrac12 A$ | $\tfrac12 A$ |
| Lipped channel | the same integral with its lips | the same integral with its lips |

`timoshenko.rs` holds the two channels' polynomials.

## The angle

An angle's legs are not its principal axes, so it has values about both pairs. `I_y`, `I_z` and `I_yz` are about axes along the legs, and

$$I_{u,v} = \frac{I_y + I_z}{2} \pm \sqrt{\left(\frac{I_y - I_z}{2}\right)^2 + I_{yz}^2}, \qquad
\tan 2\alpha = \frac{-2 I_{yz}}{I_y - I_z} .$$

`alpha` turns y onto the major axis u. **A beam that takes two second moments takes `I_u` and `I_v`, on axes turned by `alpha`.** `I_y` and `I_z` with
the product left out describe another section.

- The shear centre is where the middle lines of the legs cross. Both lines pass through it, so on the middle line an angle does not
  warp, and `I_w` is 0.
- The four shear areas are each for a force along that axis alone, with the bending unsymmetric. For unequal legs a force along u also
  shears the section along v, by a term that two shear areas cannot hold.
- The toes are square. A rolled angle's are rounded. Beside the values that EN 10056-1 prints for its 91 sizes the area here is 0.2 to 1.5 % larger,
  and the second moments are 0.6 to 5.2 % larger.

With a root radius, `I_T` is the Blue Book's form for a rolled angle:

$$I_T = \tfrac13 (b + h - t)\,t^3 + \alpha_3 D_3^4 - 0.21\,t^4, \qquad \alpha_3 = 0.0768 + 0.0479\,\frac{r}{t}, \qquad
D_3 = 2\left(3r + 2t - \sqrt{2}\,(2r + t)\right)$$

It is taken up to $r/t = 2$. The rolled angles of EN 10056-1 lie between 0.51 and 1.75.

## Fibre moment and Wagner's coefficients

Both are exact integrals over the shape, and each is a call of its own.

**`fibre_moment`** is what a member gains in torsion as it twists far, when its outer fibres stretch. With $\rho$ the distance from the pole,

$$I_n = \int \rho^4\,dA - \frac{1}{A}\left(\int \rho^2\,dA\right)^2 ,$$

and the moment at the twist rate $\theta'$ grows by $\tfrac12 E I_n \theta'^3$.

**`wagner`** couples bending and twist in a section with fewer than two axes of symmetry, as lateral buckling needs it. About the shear centre $(y_0, z_0)$,

$$\beta_y = \frac{\int y\,(y^2 + z^2)\,dA}{I_z} - 2y_0, \qquad \beta_z = \frac{\int z\,(y^2 + z^2)\,dA}{I_y} - 2z_0 .$$

For an angle, on axes along its legs, the two are one vector that also holds the product of inertia.

## How near the closed forms are

Area, second moments and moduli are exact for the shape as described. The torsion constant, the warping constant, the shear centre and the
shear areas of a thin-walled section are not: they take each wall as a line.

`scripts/continuum.py` computes them without that step. It solves Saint-Venant's torsion and the shear problem on the whole cross-section, its
fillets and rounded corners included, by finite elements of the fourth degree. On a solid rectangle it gives the exact values. The table shows how far the
library is above (+) or below (−) it, in percent.

| Section | $I_T$ | $I_w$ | $y_o$ | $z_o$ | $A_{s,y}$ | $A_{s,z}$ | $A_{s,u}$ | $A_{s,v}$ |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| IPE 300 | +0.8 | +1.7 |  |  | −9.0 | −5.3 |  |  |
| HE 300 B | +1.0 | +2.4 |  |  | −7.5 | −11.9 |  |  |
| HE 300 M | −0.3 | +2.7 |  |  | −5.7 | −14.1 |  |  |
| Welded I 800x300x10x20 | +2.7 | +0.1 |  |  | −0.6 | −1.2 |  |  |
| Channel 200x80x6x10 | +5.4 | −1.1 | +0.6 |  | −5.1 | −2.3 |  |  |
| Channel 200x75x8.5x11.5 | +4.4 | −1.7 | +1.1 |  | −7.3 | −2.6 |  |  |
| **Channel 100x50x10x20** | **+26** | **−18** | **+10** |  | **−19** | **−15** |  |  |
| Lipped channel 200x65x2x20 | −0.1 | 0.0 | 0.0 |  | −1.4 | −0.4 |  |  |
| RHS 200x100x5 | −0.5 |  |  |  | −1.7 | −0.5 |  |  |
| SHS 100x100x10 | −2.1 |  |  |  | −3.9 | −3.9 |  |  |
| Box 600x400x20 | −1.9 |  |  |  | −2.7 | −1.4 |  |  |
| CHS 168.3x8 | 0.0 |  |  |  | −0.4 | −0.4 |  |  |
| CHS 60.3x10 | 0.0 |  |  |  | −6.1 | −6.1 |  |  |
| Rectangle 100x200 | 0.0 |  |  |  | 0.0 | 0.0 |  |  |
| Angle 100x100x10 | +1.5 |  | +3.6 | +3.6 | −7.2 | −7.2 | −3.3 | −11.2 |
| Angle 200x100x12 | +1.2 |  | +0.3 | +4.6 | −14.3 | −2.1 | −13.1 | −5.8 |
| **Angle 50x50x15** | **+8** |  | **+16** | **+16** | **−23** | **−23** | **−27** | **−19** |

The two in bold have walls that are not thin: the channel's flange is two fifths of its width, the angle's leg three tenths. **Nothing refuses such a wall,** so
look at the proportions before you take these properties. Area, second moments and moduli stay exact.

The same over the 2,005 entries of the catalogue, as the least, the middle and the greatest difference in percent:

| Family | $I_T$ | $I_w$ | $A_{s,y}$ | $A_{s,z}$ |
| --- | --- | --- | --- | --- |
| IPE | −0.2, +0.4, +3.0 | +0.9, +1.9, +3.4 | −11.9, −9.3, −5.8 | −7.8, −5.3, −2.3 |
| HE | −0.4, −0.1, +5.8 | +1.1, +2.2, +5.8 | −10.5, −6.7, −4.9 | −20.4, −11.0, −3.2 |
| UB | −0.4, −0.1, +1.1 | +0.5, +1.0, +2.3 | −11.6, −5.4, −2.8 | −8.1, −3.4, −1.9 |
| UC | −0.2, 0.0, +0.8 | +1.0, +1.5, +2.4 | −6.7, −4.3, −3.6 | −14.8, −9.6, −6.1 |
| W | −0.4, 0.0, +0.8 | +0.4, +0.9, +5.9 | −9.9, −4.2, −2.6 | −22.1, −4.2, −1.7 |
| Rectangular HSS | −4.1, −0.5, −0.1 |  | −10.9, −2.1, −0.5 | −6.6, −0.7, +2.4 |
| Round HSS | 0.0 |  | −2.2, −0.3, 0.0 | −2.2, −0.3, 0.0 |

What to read from it:

- **The torsion constant of a rolled I is good to 1 %** for 557 of the 578. The other 21 have a large root radius on a thin flange: the fit is 1 to
  3 % high for an $r/t_f$ between 1.4 and 1.75, and 3.2 to 5.8 % high for the four above that, HE 220 A, HE 300 A, HE 200 A and HE 280 A.
- **$\sum l t^3/3$ is a few percent high** on a channel and a welded I, since a wall gives up some stiffness at its free ends. The fillets of a rolled channel, which the
  shape does not have, add stiffness back.
- **Bredt's formula is low** by the wall's own twist, which it leaves out: half a percent on a common tube, 4 % on the thickest.
- **Most of the shear areas are low**, more so on short, stocky sections: the middle lines know nothing of the fillets and of how thick a flange is, and both
  carry a part of the shear. A beam on these areas is a little too soft in shear. Where shear gives a tenth of the deflection, 10 % of it is 1 % of
  the whole.

## What is left out

- Tapered flanges (IPN, UPN) and the toe radii of rolled channels and angles.
- The root radii of a channel. A rolled channel is therefore a little stronger than its `u` shape.
- The rounded corners of a lipped channel, which make it weaker than its `c` shape. With an inside radius of 3 mm on 200x65x2x20 the real profile has 2 %
  less area, 3 and 4 % less second moment about y and z, and 4.5 % less warping constant. EN 1993-1-3 5.1 gives reductions for this.
- Net sections, holes, and effective widths for local buckling. The lipped channel's values are for the gross section.
- Residual stresses and tolerances: the dimensions are nominal.
- Plastic moduli of the lipped channel and the angle, and moduli of an angle about axes along its legs.

## Sources

- A. J. C. B. de Saint-Venant, *De la torsion des prismes* (1855): the torsion of solid sections.
- R. Bredt (1896): the shear flow in a closed thin wall.
- V. Z. Vlasov, *Thin-walled elastic beams*: warping and the shear centre of open sections.
- G. R. Cowper, "The shear coefficient in Timoshenko's beam theory", *J. Appl. Mech.* 33 (1966), 335–340.
- F. Gruttmann and W. Wagner, "Shear correction factors in Timoshenko's beam theory for arbitrary shaped cross-sections", Universität
  Karlsruhe, Institut für Baustatik, Mitteilung 6 (2001), eqs. (20) and (21).
- Steel Construction Institute, publication P057, and the explanatory notes of the SCI Blue Book (Eurocode 3, section 3.2.6): the
  torsion constant of rolled I sections and angles.
- N. S. Trahair, M. A. Bradford, D. A. Nethercot and L. Gardner, *The behaviour and design of steel structures to EC3*, 4th ed.: the shear
  centre of a channel.
- Forest Products Laboratory, *Wood Handbook*, FPL-GTR-282, eq. 9-11: the torsion constant of a rectangle.
- EN 1993-1-1, 6.2.6(3); EN 1993-1-3, 5.1; EN 10365; EN 10056-1.
