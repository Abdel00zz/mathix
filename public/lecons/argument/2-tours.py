#! description {Un point fait un tour complet dans un sens, puis dans l'autre, et revient à la même place. En dessous, sur une droite graduée en multiples de pi, trois angles espacés d'un tour se marquent.}
class Tours(Scene):
    def construct(self):
        k = TOUT
        C, R, th = p(0, 1.42) * k, 1.5 * k, 50 * D
        L, u = -2.35 * k, 0.42 * k  # la droite des angles : sa hauteur, et un radian
        t = ValueTracker(th)

        def sur(x):
            return p(u * (x - 0.45), L)

        def spirale(a, b, couleur=OR, e=TRAIT):
            """Un angle qui peut dépasser un tour : le rayon grandit un peu, les tours ne se recouvrent pas."""
            n = max(4, int(abs(b - a) / 0.08))
            rho = lambda x: (0.5 + 0.07 * abs(x)) * k
            P = [polaire(rho(a + (b - a) * i / n), a + (b - a) * i / n, C) for i in range(n + 1)]
            return VGroup(VMobject(stroke_color=couleur, stroke_width=e, fill_opacity=0).set_points_as_corners(P[:-1]), tete(P[-1], unite(P[-1] - P[-3]), couleur, 0.2))
        plan = feuille(C, -4, 4, -2, 2, 0.75 * k)
        cercle = Circle(radius=R, color=GRIS, stroke_width=CONSTRUIT).move_to(C)
        bras = always_redraw(lambda: VGroup(fleche(C, polaire(R, t.get_value(), C), CIEL, FORT), point(polaire(R, t.get_value(), C))))
        ang = always_redraw(lambda: spirale(0, t.get_value()))
        m = nom("M", CORAIL, polaire(R + 0.34, th, C))

        # La droite des angles : une graduation par demi-tour.
        droite = VGroup(segment(sur(-2.72 * PI), sur(3.16 * PI), GRIS, CONSTRUIT), tete(sur(3.2 * PI), RIGHT, GRIS, 0.2))
        for n, tex in ((-2, r"-2\pi"), (-1, r"-\pi"), (0, "0"), (1, r"\pi"), (2, r"2\pi")):
            droite.add(segment(sur(n * PI) - p(0, 0.08), sur(n * PI) + p(0, 0.08), GRIS, CONSTRUIT), nom(tex, GRIS, sur(n * PI) + p(-0.1 if n < 0 else 0, -0.36), PETIT))
        curseur = always_redraw(lambda: point(sur(t.get_value()), OR, 0.09))

        def marque(x, tex):
            haut = "frac" in tex
            return VGroup(point(sur(x), OR, 0.09), nom(tex, OR, sur(x) + p(0, 0.47 if haut else 0.34), 26 if haut else PETIT))

        self.next_section("Déroulons l’angle sur une droite. Un tour de plus : $M$ retrouve sa place, l’angle gagne $2\\pi$.")
        self.play(FadeIn(plan), FadeIn(cercle), FadeIn(bras), FadeIn(m), FadeIn(ang), run_time=0.7)
        self.play(FadeIn(droite), FadeIn(curseur), FadeIn(nom(r"\theta", OR, sur(th) + p(0, 0.34), PETIT)), run_time=0.6)
        self.wait(0.8)
        self.add(point(sur(th), OR, 0.09))
        self.add_sound("glisse 2 7 2.4")
        self.play(t.animate.set_value(th + TAU), run_time=2.6, rate_func=DOUX)
        self.add_sound("cloche 4")
        self.play(FadeIn(marque(th + TAU, r"\theta+2\pi")), run_time=0.4)
        self.wait(1.4)

        self.next_section("Un tour dans l’autre sens : même point encore, et l’angle perd $2\\pi$.")
        self.play(t.animate.set_value(th), run_time=0.9, rate_func=DOUX)
        self.add_sound("glisse 7 2 2.4")
        self.play(t.animate.set_value(th - TAU), run_time=2.2, rate_func=DOUX)
        self.add_sound("cloche 3")
        self.play(FadeIn(marque(th - TAU, r"\theta-2\pi")), run_time=0.4)
        self.wait(1.4)

        self.next_section(r"\propriete{Deux arguments de $z$ diffèrent d’un nombre entier de tours : $\arg(z)\equiv\theta\ [2\pi]$.}")

        def saut(a, b):
            g, d = sur(a) + p(0.1, 0.62), sur(b) + p(-0.1, 0.62)
            return VGroup(ArcBetweenPoints(d, g, angle=70 * D, color=MAUVE, stroke_width=CONSTRUIT), tete(d, unite(p(0.72, -0.6)), MAUVE, 0.19), nom(r"+2\pi", MAUVE, 0.5 * (g + d) + p(0, 0.58), PETIT))
        self.play(t.animate.set_value(th), run_time=0.8, rate_func=DOUX)
        for i, a in enumerate((th - TAU, th)):
            self.add_sound(f"goutte {3 + 2 * i}")
            self.play(FadeIn(saut(a, a + TAU)), run_time=0.5)
            self.wait(0.3)
        self.wait(3.2)

        self.next_section(r"\definition{L’\textbf{argument principal} est l’unique argument situé dans $\left]-\pi\,;\pi\right]$.}")
        bande = segment(sur(-PI), sur(PI), CORAIL, 11, 0.95)
        bornes = VGroup(segment(sur(-PI) - p(0, 0.16), sur(-PI) + p(0, 0.16), CORAIL, TRAIT), segment(sur(PI) - p(0, 0.16), sur(PI) + p(0, 0.16), CORAIL, TRAIT))
        self.add_sound("cloche 6")
        self.play(GrowFromCenter(bande), FadeIn(bornes), run_time=0.9)
        self.bring_to_front(curseur)
        self.wait(4.2)

        self.next_section(r"\application{Un argument de $z$ est $\dfrac{17\pi}{6}$. Trouver son argument principal.}")
        garde = (plan, cercle, bras, ang, droite, curseur, bande, bornes)
        self.play(*[FadeOut(x) for x in self.mobjects if x not in garde], t.animate.set_value(0.05), run_time=0.6)
        self.add_sound("glisse 2 8 2")
        self.play(t.animate.set_value(17 * PI / 6), run_time=2.0, rate_func=DOUX)
        self.play(FadeIn(marque(17 * PI / 6, r"\dfrac{17\pi}{6}")), run_time=0.3)
        self.wait(0.3)
        self.next_section(r"\ligne[On a]{\dfrac{17\pi}{6}>\pi}{Cet angle est hors de la zone : il dépasse un demi-tour.}")
        self.add_sound("goutte 2")
        self.wait(1.9)
        self.next_section(r"\ligne[Alors]{on enlève un tour : $\dfrac{17\pi}{6}-2\pi=\dfrac{5\pi}{6}$}{}")
        self.add_sound("glisse 7 3 1.4")
        self.play(t.animate.set_value(5 * PI / 6), run_time=1.5, rate_func=DOUX)
        self.play(FadeIn(marque(5 * PI / 6, r"\dfrac{5\pi}{6}")), run_time=0.3)
        self.wait(0.7)
        self.next_section(r"\ligne[Or]{-\pi<\dfrac{5\pi}{6}\leq\pi}{Cette fois, l’angle est dans la zone.}")
        self.add_sound("goutte 4")
        self.wait(1.9)
        self.next_section(r"\resultat[Donc]{l’argument principal de $z$ est $\dfrac{5\pi}{6}$}{}")
        self.add_sound("accord 3")
        self.wait(2.2)
