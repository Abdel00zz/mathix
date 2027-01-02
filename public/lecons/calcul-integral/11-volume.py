#! description {Le profil du vase dans l'espace. Un rectangle fin tourne autour de l'axe et dessine un disque. Les disques s'empilent, de plus en plus fins, et deviennent le vase. Le vase se redresse.}
class Volume(ThreeDScene):
    def construct(self):
        u, x0 = 1.06, -2.15
        place = lambda x, r=0.0, a=0.0: p(x0 + u * x, -u * r * np.sin(a), u * r * np.cos(a))
        self.set_camera_orientation(phi=74 * DEGREES, theta=-53 * DEGREES, zoom=0.9 if HAUT else 0.98)
        axe = segment(place(-0.5), place(4.75), GRIS, CONSTRUIT)
        haut = VMobject(stroke_color=CIEL, stroke_width=FORT, fill_opacity=0).set_points_smoothly([place(x, profil(x)) for x in np.linspace(0, 4, 40)])
        sous = plein([place(0)] + [place(x, profil(x)) for x in np.linspace(0, 4, 40)] + [place(4)], CIEL, 0.3)

        def disque(g, d, r, angle=TAU, couleur=CIEL, bords=(0, 1), tours=72):
            """Ce que balaie le rectangle posé sur l'axe entre g et d, de hauteur r."""
            style = dict(lisse=True, fill_color=couleur, fill_opacity=1, stroke_color=NUIT, stroke_opacity=0.75, contour=1.4)
            V = VGroup(*[Surface(lambda s, w, x=(g, d)[i]: place(x, max(r * s, 1e-3), w), u_range=[0, 1], v_range=[0, angle], resolution=(2, tours), **style) for i in bords])
            return V.add(Surface(lambda s, w: place(g + (d - g) * s, r, w), u_range=[0, 1], v_range=[0, angle], resolution=(2, tours), **style))

        def pile(n):
            """Une face cachée entre deux disques ne se dessine pas."""
            l = 4 / n
            return [disque(i * l, (i + 1) * l, profil((i + 0.5) * l), bords=(0, 1) if i == 0 else (0, 1) if i == n - 1 else (0,)) for i in range(n)]

        self.next_section("Revenons au vase, couché sur l’axe. Voici son profil, et une tranche de hauteur $f(x)$.")
        g, l = 2.5, 0.5
        r = profil(g + l / 2)
        lame = plein([place(g), place(g, r), place(g + l, r), place(g + l)], OR, 0.9)
        self.add(axe, sous, haut)
        self.wait(1.3)
        self.add_sound("cloche 5")
        self.play(FadeIn(lame), run_time=0.6)
        self.wait(2.8)

        self.next_section("Elle tourne autour de l’axe et dessine un disque, de rayon $f(x)$.")
        tour = ValueTracker(0.05)
        seul = always_redraw(lambda: disque(g, g + l, r, tour.get_value(), OR))
        self.play(FadeOut(sous), run_time=0.4)
        self.add(seul)
        self.add_sound("glisse 1 6 2.6")
        self.play(tour.animate.set_value(TAU), run_time=2.6, rate_func=LENT)
        self.remove(lame)
        bout = g + l + 0.02
        rayon = VGroup(segment(place(bout), place(bout, r), NUIT, TRAIT), MathTex("f(x)", font_size=36, color=NUIT).move_to(place(bout, 0.5 * r) + p(0, 0.72)).fix_orientation())
        self.add_sound("cloche 7")
        self.play(FadeIn(rayon), run_time=0.5)
        self.wait(1.6)

        self.next_section("L’aire du disque est $\\pi\\,(f(x))^2$. Avec son épaisseur $\\mathrm dx$, son volume est $\\pi\\,(f(x))^2\\,\\mathrm dx$.")
        seul.clear_updaters()
        self.add_sound("accord 3")
        self.wait(4.6)

        self.next_section("Toutes les tranches tournent. Les disques s’empilent et remplissent le vase.")
        D = pile(8)
        self.play(FadeOut(rayon), run_time=0.3)
        for k, d in enumerate(D):
            self.add_sound("corde %d" % (k + 1))
            self.play(FadeIn(d), *([FadeOut(seul)] if k == 5 else []), run_time=0.24)
        fin = Surface(lambda s, w: place(4 * s, profil(4 * s), w), u_range=[0, 1], v_range=[0, TAU], lisse=True, resolution=(24, 96), fill_color=CIEL, fill_opacity=1, stroke_color=NUIT, stroke_opacity=0.75, contour=2)
        fonds = [Surface(lambda s, w, x=x: place(x, max(s * profil(x), 1e-3), w), u_range=[0, 1], v_range=[0, TAU], lisse=True, resolution=(2, 96), fill_color=c, fill_opacity=1, stroke_color=NUIT, stroke_opacity=0.75, contour=2) for x, c in ((0, CIEL), (4, "#A9DBFB"))]
        vase = VGroup(fin, *fonds)
        self.wait(0.5)
        self.add_sound("accord 4")
        self.play(FadeIn(vase), *[FadeOut(d) for d in D], FadeOut(haut), run_time=0.9)
        self.wait(1.3)

        self.next_section(r"\propriete{Dans un repère orthonormé, le \textbf{volume} du solide, en unités de volume, est $V=\pi\int_a^b(f(x))^2\,\mathrm dx$.}")
        self.add_sound("accord 5")
        self.wait(5.0)

        self.next_section(r"\application{Notre vase : $f(x)=e^{\frac x4}$ sur $[0\,;4]$, et l’unité est $1$ dm. Redressons-le.}")
        self.play(FadeOut(axe), run_time=0.3)
        self.add_sound("glisse 2 6 1.6")
        self.play(Rotate(vase, -PI / 2, axis=UP, about_point=place(2)), run_time=1.6, rate_func=LENT)
        self.wait(1.9)
        self.next_section(r"\ligne[On a]{V=\pi\int_0^4\left(e^{\frac x4}\right)^2\mathrm dx=\pi\int_0^4 e^{\frac x2}\,\mathrm dx}{Le carré double l’exposant.}")
        self.add_sound("goutte 5")
        self.wait(3.0)
        self.next_section(r"\ligne{=\pi\Big[2e^{\frac x2}\Big]_0^4=2\pi(e^2-1)}{Une primitive, et les deux bornes.}")
        self.add_sound("goutte 6")
        self.wait(2.9)
        self.next_section(r"\resultat[Donc]{V\approx40\ \text{dm}^3=40\ \text{litres}}{Un décimètre cube contient un litre. Le vase est mesuré.}")
        self.add_sound("cloche 11")
        self.wait(3.2)

        self.next_section("Aire, moyenne ou volume : on coupe en tranches fines, puis on additionne. C’est toute l’idée de l’intégrale.")
        self.add_sound("accord 4")
        self.wait(4.4)
