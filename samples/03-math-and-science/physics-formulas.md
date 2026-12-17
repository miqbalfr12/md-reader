---
title: Physics & Thermodynamics Notes
topic: Classical & Quantum Mechanics
tags: [physics, footnotes, katex, notes]
---

# Physics Reference Notes

A compact academic-style note mixing headings, superscripts/subscripts, KaTeX expressions, and footnotes[^thermo].

## Kinematics & Energy

For constant acceleration $a$, displacement follows $s(t) = s_0 + v_0 t + \frac{1}{2}at^2$ and kinetic energy is $K = \frac{1}{2}mv^2$.

Gravitational potential between masses $M$ and $m$ separated by $r$:

$$
U(r) = -\frac{G M m}{r}
$$

## Wave Equation & Uncertainty

Time-dependent Schrödinger equation[^schrodinger]:

$$
i\hbar \frac{\partial}{\partial t}\Psi(\mathbf{r}, t) = \left[ -\frac{\hbar^2}{2m}\nabla^2 + V(\mathbf{r}, t) \right]\Psi(\mathbf{r}, t)
$$

Heisenberg position-momentum relation: $\Delta x\,\Delta p \ge \frac{\hbar}{2}$.

[^thermo]: Rendered entirely offline using vendored KaTeX `.woff2` fonts bundled in the binary.
[^schrodinger]: Verified in Light, Dark, Sepia, and PDF light-paper export modes.
