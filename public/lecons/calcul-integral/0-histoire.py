#! description {Des lignes très fines remplissent une surface au bord courbe. La lettre S s'étire et devient le signe de l'intégrale. Une image d'IRM se multiplie en une pile de tranches. Reste un vase évasé, avec un point d'interrogation.}
class Histoire(Scene):
    """Un récit, sans question : le signe de Leibniz, et ce qu'il mesure aujourd'hui."""

    def construct(self):
        R = (p(-3.3, -1.7), 1.1, 1.0)
        bosse = lambda x: 2.1 + 1.05 * np.sin(1.15 * x - 0.9) + 0.14 * x

        self.next_section("En $1675$, à Paris, Leibniz cherche l’aire d’une figure au bord courbe.")
        bord = courbe(R, bosse, 0, 6, CIEL)
        cadre = VGroup(segment(en(R, 0), en(R, 6), GRIS), segment(en(R, 0), en(R, 0, bosse(0)), GRIS), segment(en(R, 6), en(R, 6, bosse(6)), GRIS))
        fond = aire(R, bosse, 0, 6, CIEL, 0.2)
        self.add_sound("souffle 2")
        self.play(FadeIn(cadre), Create(bord), run_time=1.4, rate_func=LENT)
        self.play(FadeIn(fond), run_time=0.6)
        self.wait(1.9)

        self.next_section("Son idée : la remplir de lignes très fines, puis les additionner.")
        X = np.linspace(0.06, 5.94, 50)
        lignes = VGroup(*[segment(en(R, x, 0.02), en(R, x, bosse(x) - 0.04), OR, 4.2, 0.95) for x in X])
        self.add_sound("glisse 1 7 2.2")
        self.play(LaggedStart(*[Create(l) for l in lignes], lag_ratio=0.06), run_time=2.4, rate_func=DOUX)
        self.wait(2.0)

        self.next_section("En latin, somme se dit « summa ». Leibniz étire le S : voici le signe $\\int$.")
        S = MathTex(r"\mathrm{S}", font_size=190, color=OR)
        signe_s = MathTex(r"\int", font_size=250, color=OR)
        self.play(*[l.animate.move_to(p(0, 0)).scale(0.2).set_opacity(0) for l in lignes], FadeOut(bord), FadeOut(cadre), FadeOut(fond), run_time=0.9, rate_func=LENT)
        self.add_sound("cloche 4")
        self.play(FadeIn(S, scale=0.8), run_time=0.6, rate_func=VIF)
        self.wait(1.3)
        self.add_sound("glisse 3 8 1.3")
        self.play(S.animate.stretch(signe_s.height / S.height, 1).stretch(0.72, 0), run_time=1.3, rate_func=LENT)
        self.play(FadeOut(S), FadeIn(signe_s), run_time=0.6)
        self.add_sound("accord 4")
        self.wait(2.0)

        self.next_section("Un appareil d’IRM fait de même : il photographie le corps tranche par tranche.")
        une = ImageMobject("irm.webp")
        une.height = 5.9
        self.add_sound("souffle 2")
        self.play(FadeOut(signe_s, scale=1.4), FadeIn(une, scale=0.85), run_time=1.0, rate_func=LENT)
        self.wait(2.6)

        self.next_section("En empilant ces tranches, on mesure un organe sans l’ouvrir.")
        tours = [0.72, 0.86, 0.95, 1.0, 1.0, 0.95, 0.86, 0.72]
        pile = []
        for k, t in enumerate(tours):
            m = ImageMobject("irm.webp")
            m.height = 4.9 * t
            m.stretch(0.34, 1).move_to(p(0, -2.0 + 0.56 * k))
            pile.append(m)
        self.play(une.animate.scale(4.9 * tours[0] / 5.9).stretch(0.34, 1).move_to(p(0, -2.0)), run_time=1.1, rate_func=LENT)
        for k, m in enumerate(pile[1:]):
            self.add_sound("corde %d" % (k + 2))
            self.play(FadeIn(m, shift=0.35 * DOWN), run_time=0.3, rate_func=VIF)
        self.wait(2.0)

        self.next_section("Et ce vase, combien de litres contient-il ? Nous le mesurerons de la même façon, tranche par tranche.")
        k, sol = 1.08, -2.3
        H = np.linspace(0, 4, 40)
        rond = lambda h, couleur=CIEL, e=CONSTRUIT, clair=0.0: Ellipse(width=2 * k * profil(h), height=0.44 * k * profil(h), color=couleur, stroke_width=e, fill_color=couleur, fill_opacity=clair).move_to(p(0, sol + k * h))
        corps = plein([p(k * profil(h), sol + k * h) for h in H] + [p(-k * profil(h), sol + k * h) for h in H[::-1]], CIEL, 0.16)
        bords = VGroup(*[VMobject(stroke_color=CIEL, stroke_width=TRAIT, fill_opacity=0).set_points_smoothly([p(s * k * profil(h), sol + k * h) for h in H]) for s in (-1, 1)])
        vase = VGroup(corps, rond(0, CIEL, TRAIT, 0.14), bords, rond(4, CIEL, TRAIT, 0.14))
        self.play(FadeOut(une), *[FadeOut(m) for m in pile[1:]], run_time=0.7)
        self.add_sound("accord 3")
        self.play(FadeIn(vase, shift=0.3 * UP), run_time=0.9, rate_func=VIF)
        quoi = mystere(OR, p(0, -0.25), 96)
        self.play(FadeIn(quoi, scale=0.8), run_time=0.6)
        self.wait(1.4)
        fines = VGroup(*[rond(h, OR, 2.4) for h in np.linspace(0.3, 3.7, 12)])
        self.add_sound("glisse 2 8 1.5")
        self.play(FadeOut(quoi), LaggedStart(*[FadeIn(c) for c in fines], lag_ratio=0.3), run_time=1.6)
        self.wait(1.6)
