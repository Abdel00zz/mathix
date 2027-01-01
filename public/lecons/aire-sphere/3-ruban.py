#! description {Une bande quitte la sphère et se déroule en ruban. De profil, deux triangles semblables montrent que son aire ne dépend que de sa hauteur.}
class Ruban(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=72 * DEGREES, theta=-90 * DEGREES, zoom=1.2 * TOUT)
        R = 2.05
        H = 0.38

        def mesures(z):
            """Rayon et largeur de la bande de hauteur H dont le milieu est à la hauteur z."""
            rho = np.sqrt(R * R - z * z)
            return rho, H * R / rho

        def ruban(z0, t, y=0.0, z=None):
            rho, s = mesures(z0)
            c = rho / max(1 - t, 1e-4)
            penche = (1 - t) * np.arcsin(z0 / R)

            def f(u, v):
                q = c - v * np.sin(penche)
                a = rho * u / c
                return np.array([q * np.sin(a), y - rho + c - q * np.cos(a), (z0 if z is None else z) + v * np.cos(penche)])
            return Surface(f, u_range=[-PI, PI], v_range=[-s / 2, s / 2], lisse=True, resolution=(96, 3), fill_color=OR, verso="#D99F35", stroke_color=NUIT, contour=2)

        def trouee(z):
            return VGroup(bande(R, -R, z - H / 2, EAU, 0.26, 0), bande(R, z + H / 2, R, EAU, 0.26, 0))

        z = ValueTracker(1.0)
        rho, s = mesures(1.0)
        self.next_section(r"Voici une seule bande. Appelons $\rho$ son rayon et $s$ sa largeur.")
        fond = always_redraw(lambda: trouee(z.get_value()))
        b = always_redraw(lambda: bande(R, z.get_value() - H / 2, z.get_value() + H / 2, OR, contour=2))

        def reperes():
            h = z.get_value()
            r1, _ = mesures(h)
            axe = dans(0, 0, h)
            bord = dans(r1, 0, h)
            n = lettre(r"\rho", 60, IVOIRE, axe + dans(r1 * 0.5, 0, 0.34))
            m = lettre("s", 56, OR, dans(r1 + 0.42, 0, h + 0.24))
            return VGroup(Dot3D(axe, radius=0.06, color=IVOIRE), Line(axe, bord, color=IVOIRE, stroke_width=6), n, m)
        cotes = always_redraw(reperes)
        self.add(fond, b)
        self.wait(0.5)
        self.add_sound("corde 3")
        self.play(FadeIn(cotes), run_time=0.7)
        self.wait(2.6)

        self.next_section(r"Plus haut, $\rho$ diminue et $s$ augmente. La hauteur $h$, elle, ne change pas.")
        self.add_sound("glisse 2 6 2")
        self.play(z.animate.set_value(1.62), run_time=2.0, rate_func=DOUX)
        self.wait(0.7)
        self.add_sound("glisse 6 3 1.4")
        self.play(z.animate.set_value(1.0), run_time=1.4, rate_func=DOUX)
        self.wait(0.4)

        self.next_section(r"Coupée puis déroulée, elle est presque un ruban : longueur $2\pi\rho$, largeur $s$.")
        t = ValueTracker(0)
        self.move_camera(zoom=TOUT, run_time=0.6, rate_func=DOUX)
        self.remove(b, cotes)
        fixe = trouee(1.0)
        self.remove(fond)
        self.add(fixe)
        r = always_redraw(lambda: ruban(1.0, t.get_value(), z=1.0 - t.get_value() ** 2))
        self.add(r)
        self.add_sound("glisse 1 5 2.6")
        self.play(FadeOut(fixe), t.animate.set_value(1), run_time=2.6, rate_func=DOUX)
        self.move_camera(phi=88 * DEGREES, run_time=0.6)
        L = PI * rho
        long = VGroup(DoubleArrow(dans(-L, -rho, -0.85), dans(L, -rho, -0.85), color=IVOIRE, stroke_width=5, buff=0, tip_length=0.22), lettre(r"2\pi\rho", 64, IVOIRE, dans(0, -rho, -1.35)))
        large = VGroup(DoubleArrow(dans(-1.5, -rho - 0.02, -s / 2), dans(-1.5, -rho - 0.02, s / 2), color=NUIT, stroke_width=4, buff=0, tip_length=0.13), lettre("s", 64, OR, dans(-1.5, -rho, 0.62)))
        self.add_sound("cloche 4")
        self.play(FadeIn(long, large), run_time=0.6)
        self.wait(2.4)

        self.next_section("De profil, la bande cache deux triangles rectangles de même forme.")
        self.play(FadeOut(r, long, large), run_time=0.5)
        self.move_camera(phi=90 * DEGREES, theta=-90 * DEGREES, zoom=1.2 * TOUT, run_time=0.1)
        R = 3.1
        zc = 1.85
        rc = np.sqrt(R * R - zc * zc)
        e = 1.6
        centre = dans(-1.3, 0, -1.45)

        def pt(x, y):
            return centre + dans(x, 0, y)
        cercle = Arc(radius=R, start_angle=-0.35, angle=2.25, color=EAU, stroke_width=4).rotate(PI / 2, axis=RIGHT, about_point=ORIGIN).shift(centre)
        axe = DashedLine(pt(0, -0.5), pt(0, R + 0.45), color=GRIS, stroke_width=3)
        O, B, C = pt(0, 0), pt(0, zc), pt(rc, zc)
        P = pt(rc + zc * e / (2 * R), zc - rc * e / (2 * R))
        Q = pt(rc - zc * e / (2 * R), zc + rc * e / (2 * R))
        N = np.array([Q[0], 0, P[2]])
        grand = Polygon(O, B, C, color=MAUVE, stroke_width=5, fill_color=MAUVE, fill_opacity=0.22)
        petit = Polygon(P, N, Q, color=OR, stroke_width=5, fill_color=OR, fill_opacity=0.35)
        n1 = [lettre("r", 58, MAUVE, (O + C) / 2 + dans(0.2, 0, -0.28)), lettre(r"\rho", 58, MAUVE, (B + C) / 2 + dans(-0.25, 0, 0.32))]
        n2 = [lettre("s", 58, OR, (P + Q) / 2 + dans(0.3, 0, 0.2)), lettre("h", 58, OR, dans(N[0] - 0.24, 0, C[2] + 0.4))]
        self.play(FadeIn(cercle, axe), run_time=0.5)
        self.add_sound("cloche 3")
        self.play(Create(grand), FadeIn(*n1), run_time=0.8)
        self.add_sound("cloche 6")
        self.play(Create(petit), FadeIn(*n2), run_time=0.8)
        self.wait(1.2)

        self.next_section("Un quart de tour, un agrandissement : le petit triangle recouvre le grand.")
        copie = petit.copy()
        self.add(copie)
        self.add_sound("glisse 3 6 1.5")
        self.play(Rotate(copie, PI / 2, axis=UP, about_point=C), run_time=1.5, rate_func=DOUX)
        self.wait(0.3)
        arrive = Polygon(O, B, C, color=OR, stroke_width=5, fill_color=OR, fill_opacity=0.35)
        self.add_sound("accord 4")
        self.play(Transform(copie, arrive), run_time=1.3, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\propriete{Les triangles sont semblables : $\dfrac{s}{h}=\dfrac{r}{\rho}$. Donc \textbf{$\rho\times s=r\times h$}.}")
        self.play(FadeOut(copie), run_time=0.6)
        self.wait(4.4)

        self.next_section(r"\propriete{Aire d’une bande : $2\pi\rho\times s=$ \textbf{$2\pi r\times h$}. Seule sa hauteur compte.}")
        R = 2.05
        fini = VGroup(bande(R, -R, -0.24, EAU, 0.2, 0), bande(R, 0.24, 1.42, EAU, 0.2, 0), bande(R, 1.9, R, EAU, 0.2, 0))
        haut = bande(R, 1.42, 1.9, CORAIL, rangs=6)
        milieu = bande(R, -0.24, 0.24, MAUVE, rangs=6)
        self.play(FadeOut(cercle, axe, grand, petit, *n1, *n2), run_time=0.4)
        self.move_camera(phi=72 * DEGREES, theta=-60 * DEGREES, zoom=1.2 * TOUT, run_time=0.1)
        self.play(FadeIn(fini, haut, milieu), run_time=0.7)
        self.add_sound("cloche 6")
        self.play(Indicate(haut, color=CORAIL, scale_factor=1.06), run_time=0.8)
        self.add_sound("cloche 6")
        self.play(Indicate(milieu, color=MAUVE, scale_factor=1.06), run_time=0.8)
        self.wait(2.2)
