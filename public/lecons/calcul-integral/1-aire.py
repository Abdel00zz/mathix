#! description {La surface sous la courbe de la fonction exponentielle de x sur 4, entre 0 et 4. Quatre rectangles tiennent dessous, quatre autres dépassent. Les rectangles s'affinent, 8, 16, 32 puis 64, et l'écart disparaît.}
class Aire(Scene):
    def construct(self):
        R, f = VASE, profil
        fond = feuille(R, (0, 4), (0, 3), (4,), (1,))

        self.next_section("Voici le profil du vase : la courbe de $f(x)=e^{\\frac x4}$, entre $0$ et $4$.")
        c = courbe(R, f, 0, 4)
        self.add_sound("souffle 2")
        self.play(FadeIn(fond), run_time=0.7)
        self.add_sound("glisse 2 6 1.4")
        self.play(Create(c), run_time=1.4, rate_func=DOUX)
        self.wait(2.1)

        self.next_section("Quelle est l’aire de la surface bleue ? Aucune formule de géométrie ne la donne.")
        s = aire(R, f, 0, 4)
        quoi = mystere(OR, en(R, 2.1, 0.78), 84)
        self.play(FadeIn(s), run_time=0.7)
        self.add_sound("cloche 5")
        self.play(FadeIn(quoi, scale=0.8), run_time=0.5)
        self.wait(2.6)

        def dessous(n):
            return bandes(R, f, 0, 4, n, OR, 0.74, 0, None, 1.6 if n < 20 else 0.5)

        def trop(n):
            l = 4 / n
            return VGroup(*[bande(R, i * l, l, f(i * l), f(i * l + l), CORAIL, 0.5, 1.6 if n < 20 else 0.5) for i in range(n)]).couche("aire")

        self.next_section("Quatre rectangles tiennent dessous. Leur aire totale vaut environ $6{,}05$ : c’est trop peu.")
        bas = dessous(4)
        self.play(FadeOut(quoi), run_time=0.3)
        for k, b in enumerate(bas):
            self.add_sound("corde %d" % (k + 2))
            self.play(FadeIn(b, shift=0.3 * UP), run_time=0.35, rate_func=VIF)
        self.wait(2.9)

        self.next_section("Ajoutons ce qui manque, et un peu plus. On trouve environ $7{,}77$ : c’est trop.")
        haut = trop(4)
        for k, b in enumerate(haut):
            self.add_sound("goutte %d" % (k + 5))
            self.play(FadeIn(b, shift=0.3 * DOWN), run_time=0.35, rate_func=VIF)
        self.wait(2.8)

        self.next_section("Des rectangles plus fins, et l’écart fond : l’aire est entre $6{,}81$ et $6{,}93$.")
        for k, n in enumerate((8, 16, 32, 64)):
            b2, h2 = dessous(n), trop(n)
            self.add_sound("cloche %d" % (5 + 2 * k))
            self.play(FadeOut(bas), FadeOut(haut), FadeIn(b2), FadeIn(h2), run_time=0.7)
            bas, haut = b2, h2
            self.wait(0.35)
        self.wait(1.9)

        self.next_section("Chaque rectangle a pour hauteur $f(x)$ et pour largeur un petit $\\mathrm dx$ : son aire est $f(x)\\,\\mathrm dx$.")
        x, l = 2.5, 0.3
        une = bande(R, x, l, 0, f(x), OR, 0.95, 2.4).couche("courbe")
        cotes = VGroup(nom("f(x)", OR, en(R, x, 0.95) + p(-0.5, 0)), nom(r"\mathrm dx", OR, en(R, x + l / 2) + p(0, -0.34)))
        self.play(bas.animate.set_opacity(0.2), FadeOut(haut), run_time=0.6)
        self.add_sound("cloche 8")
        self.play(FadeIn(une), FadeIn(cotes), run_time=0.6)
        self.wait(3.2)

        self.next_section("La somme de toutes ces tranches se note $\\int_0^4 f(x)\\,\\mathrm dx$. C’est l’aire cherchée.")
        self.add_sound("accord 4")
        self.play(FadeOut(une), FadeOut(cotes), FadeOut(bas), s.animate.set_fill(OR, 0.55), run_time=0.9, rate_func=LENT)
        self.wait(3.3)
