---
title: KaTeX Math Stress Test
topic: Mathematics
tags: [katex, latex, offline-fonts, math]
---

# KaTeX Offline Mathematics Showcase

This document tests dense inline math, multi-line display equations, matrices, summations, and literal currency `$` escaping.

## 1. Currency vs. Inline Math

- Budget comparison: Starter costs \$15/month, Pro costs \$49/month, while self-hosted costs \$0.
- Inline Euler identity: $e^{i\pi} + 1 = 0$, Gaussian density $f(x) = \frac{1}{\sigma\sqrt{2\pi}} e^{-\frac{1}{2}\left(\frac{x-\mu}{\sigma}\right)^2}$, and norm $\|x\|_2 = \sqrt{\sum_{i=1}^{n} x_i^2}$.

## 2. Aligned Systems & Piecewise Functions

$$
\begin{aligned}
\nabla \cdot \mathbf{E} &= \frac{\rho}{\varepsilon_0} \\
\nabla \cdot \mathbf{B} &= 0 \\
\nabla \times \mathbf{E} &= -\frac{\partial \mathbf{B}}{\partial t} \\
\nabla \times \mathbf{B} &= \mu_0 \mathbf{J} + \mu_0 \varepsilon_0 \frac{\partial \mathbf{E}}{\partial t}
\end{aligned}
$$

Activation function:

$$
\text{ReLU}(x) =
\begin{cases}
x, & \text{if } x > 0 \\
0, & \text{if } x \le 0
\end{cases}
$$

## 3. Matrices and Linear Algebra

$$
A = \begin{bmatrix}
a_{11} & a_{12} & \cdots & a_{1n} \\
a_{21} & a_{22} & \cdots & a_{2n} \\
\vdots & \vdots & \ddots & \vdots \\
a_{m1} & a_{m2} & \cdots & a_{mn}
\end{bmatrix}, \quad
\det\begin{pmatrix} a & b \\ c & d \end{pmatrix} = ad - bc
$$

## 4. Series & Integrals

$$
\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}, \qquad \Gamma(z) = \int_0^{\infty} t^{z-1} e^{-t}\,dt
$$
