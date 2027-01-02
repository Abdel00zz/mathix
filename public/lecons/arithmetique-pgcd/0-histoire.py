#! description {Le portrait gravé de Pierre de Fermat. À côté, 126 points se rangent en 7 lignes égales, puis 240 points en 5 lignes égales. Les points dessinent un cadenas, et un mot se change en lettres brouillées. Restent deux nombres, 54 et 21.}
class Histoire(Scene):
    """Un récit, sans question : une lettre de 1640, et ce qu'elle protège aujourd'hui."""

    def construct(self):
        X = 0 if HAUT else min(0.235 * LARGE, 3.9)
        A = p(0, 2.05) if HAUT else p(-X, 0)  # le portrait
        B = p(0, -2.0) if HAUT else p(X, 0)  # ce que la lettre annonce
        H = 3.9 if HAUT else 6.3

        def ecrit(tex, ici, taille=54, couleur=IVOIRE):
            return MathTex(tex, font_size=taille, color=couleur).move_to(ici)

        self.next_section("En $1640$, à Toulouse, Pierre de Fermat écrit une lettre.")
        portrait = ImageMobject("fermat.webp")
        portrait.height = 1.5 * H if HAUT else 1.7 * H
        portrait.move_to(p(0, -0.1 * H))
        self.add_sound("souffle 2")
        self.play(FadeIn(portrait), run_time=0.9)
        self.play(portrait.animate.scale((1.04 if HAUT else 1.0) * H / portrait.height).move_to(A if HAUT else ORIGIN), run_time=2.4, rate_func=LENT)
        self.wait(0.8)

        self.next_section("Il y annonce une propriété surprenante des nombres premiers.")
        premiers = [2, 3, 5, 7, 11]
        place = [B + p(1.02 * (k - 2), 0) for k in range(5)] if HAUT else [B + p(1.5 * np.cos(a), 1.5 * np.sin(a)) for a in [PI / 2 - TAU * k / 5 for k in range(5)]]
        T = VGroup(*[tuile(n, OR, q, 0.86, 0.86, 44) for n, q in zip(premiers, place)])
        self.play(portrait.animate.move_to(A), run_time=1.1, rate_func=LENT)
        portrait.add_updater(lambda m, dt: m.scale(1 + 0.008 * dt))
        for k, t in enumerate(T):
            self.add_sound("corde %d" % (k + 2))
            self.play(FadeIn(t, shift=0.2 * UP), run_time=0.3, rate_func=VIF)
        self.wait(1.6)

        self.next_section("Pour $7$ : $2^7-2=126$. Et $126$ se partage exactement en $7$ parts égales.")
        u = 0.335 if HAUT else 0.3
        desordre, ordre = vrac(126, 0.3, B), rangs(7, 18, u, B)
        points = semis(desordre, OR, 0.075)
        sept = T[3].copy()
        self.play(*[FadeOut(t, scale=0.6) for t in T], FadeIn(points, scale=0.7), run_time=0.8, rate_func=LENT)
        self.wait(0.5)
        self.add_sound("glisse 1 5 1.3")
        self.play(*[m.animate.move_to(q) for m, q in zip(points, ordre)], run_time=1.3, rate_func=LENT)
        self.add_sound("accord 4")
        self.play(*[points[18 * i + j].animate.set_color(CIEL) for i in (1, 3, 5) for j in range(18)], run_time=0.5)
        self.wait(1.9)

        self.next_section("Pour $5$ : $3^5-3=240$. Et $240$ se partage exactement en $5$ parts égales.")
        pas, C5 = (0.153, B) if HAUT else (0.2, ORIGIN)
        cinq = [C5 + p(pas * (j - 23.5), 2.2 * pas * (2 - i)) for i in range(5) for j in range(48)]
        nouveaux = semis([q + p(0, -0.6) for q in cinq[126:]], OR, 0.055)
        portrait.clear_updaters()
        depart = [FadeOut(portrait, shift=0.5 * LEFT, scale=0.95)] if not HAUT else [portrait.animate.set_opacity(0.55)]
        self.add_sound("glisse 2 6 1.2")
        self.play(*depart, *[m.animate.move_to(q).scale(0.74).set_color(OR if (i // 48) % 2 == 0 else CIEL) for i, (m, q) in enumerate(zip(points, cinq))],
                  *[m.animate.move_to(q).set_color(OR if ((i + 126) // 48) % 2 == 0 else CIEL) for i, (m, q) in enumerate(zip(nouveaux, cinq[126:]))], run_time=1.3, rate_func=LENT)
        self.add_sound("cloche 8")
        self.wait(2.6)

        self.next_section("Cette propriété sert aujourd’hui à coder des messages secrets.")
        # Les mêmes points dessinent un cadenas : 40 pour l'anse, 200 pour le corps.
        C = p(0, 1.15)
        anse = [C + p(0, 0.75) + p(0.95 * np.cos(a), 1.05 * np.sin(a)) for a in np.linspace(0, PI, 40)]
        corps = rangs(10, 20, 0.155, C + p(0, -0.15))
        tous = [*points, *nouveaux]
        fond = [FadeOut(portrait)] if HAUT else []
        self.add_sound("glisse 5 2 1.2")
        self.play(*fond, *[m.animate.move_to(q).set_color(OR) for m, q in zip(tous, anse + corps)], run_time=1.2, rate_func=LENT)
        clair, secret = "SALUT", "VDOXW"
        cases = [p(0.95 * (k - 2), -1.75) for k in range(5)]
        mot = VGroup(*[tuile(r"\mathrm{%s}" % c, CIEL, q, 0.8, 0.8, 42) for c, q in zip(clair, cases)])
        code = VGroup(*[tuile(r"\mathrm{%s}" % c, CORAIL, q, 0.8, 0.8, 42) for c, q in zip(secret, cases)])
        self.play(FadeIn(mot, shift=0.25 * UP), run_time=0.5, rate_func=VIF)
        self.wait(0.5)
        for k in range(5):
            self.add_sound("goutte %d" % (6 - k))
            self.play(FadeOut(mot[k], shift=0.3 * UP), FadeIn(code[k], shift=0.3 * UP), run_time=0.28, rate_func=DOUX)
        self.wait(1.2)

        self.next_section("Pour la comprendre, une première question : quand un nombre en divise-t-il un autre ?")
        deux = VGroup(tuile(21, OR, p(-1.75, 0), 1.35, 1.35, 72), tuile(54, CIEL, p(1.75, 0), 1.35, 1.35, 72))
        self.play(*[FadeOut(m, shift=0.4 * UP) for m in tous], FadeOut(code, shift=0.4 * DOWN), run_time=0.7, rate_func=LENT)
        self.add_sound("accord 4")
        self.play(FadeIn(deux[0], shift=0.4 * RIGHT), FadeIn(deux[1], shift=0.4 * LEFT), run_time=0.7, rate_func=VIF)
        self.play(FadeIn(mystere(OR, ORIGIN, 92), scale=0.8), run_time=0.6, rate_func=VIF)
        self.wait(2.0)
