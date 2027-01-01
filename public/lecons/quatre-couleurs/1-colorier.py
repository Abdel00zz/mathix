#! description {Une carte de seize régions se colorie peu à peu avec quatre couleurs. Deux régions voisines partagent un bout de frontière. Deux cases qui ne se touchent qu'en un point ne sont pas voisines.}
class Colorier(Scene):
    def construct(self):
        k = 1.28 * TOUT
        fond = VGroup(*[region(i, VIDE, k=k) for i in range(16)])
        self.next_section("Colorions cette carte. Deux régions voisines n’ont jamais la même couleur.")
        self.play(FadeIn(fond), run_time=0.7)
        self.wait(0.5)
        ordre = [12, 14, 2, 0, 4, 6, 8, 11, 10, 15, 7, 13, 9, 5, 3, 1]
        peint = {}
        for n, i in enumerate(ordre):
            peint[i] = region(i, TEINTES[COULEUR[i]], k=k)
            self.add_sound(f"goutte {2 + COULEUR[i]}")
            self.play(FadeIn(peint[i]), run_time=0.27)
        self.wait(0.9)

        self.next_section("Cette question date de $1852$ : quatre couleurs suffisent-elles pour toutes les cartes ?")
        self.add_sound("accord 2")
        self.wait(4.9)

        self.next_section(r"\definition{Deux régions sont \textbf{voisines} quand elles partagent un bout de frontière.}")
        a, b = 8, 10
        self.play(*[peint[i].animate.set_opacity(0.22) for i in range(16) if i not in (a, b)], run_time=0.6)
        m = [(y, x) for x, y in cotes(REGIONS[a])]
        c = [q for q in cotes(REGIONS[b]) if q in m][0]
        f = VMobject(stroke_color=IVOIRE, stroke_width=10, fill_opacity=0).set_points_as_corners([k * q for q in frontiere(*c)]).set_glow(0.3, 0.6)
        self.add_sound("cloche 4")
        self.play(Create(f), run_time=0.9)
        self.wait(3.0)

        self.next_section(r"\attention{Un seul \textbf{point} commun ne suffit pas.}")
        self.clear()
        d = 1.55 * TOUT
        q = VGroup(*[verre([p(x * d, 0), p(x * d, y * d), p(0, y * d), p(0, 0)], TEINTES[0] if x * y > 0 else TEINTES[1]) for x, y in ((1, 1), (-1, 1), (-1, -1), (1, -1))])
        self.play(FadeIn(q), run_time=0.5)
        self.add_sound("grave")
        self.play(FadeIn(Dot(ORIGIN, radius=0.13, color=IVOIRE).set_glow(0.35, 0.6)), run_time=0.5)
        self.wait(3.5)

        self.next_section("Il reste une région à colorier. Regardons bien ses voisines.")
        self.clear()
        g = VGroup(*[region(i, VIDE if i == 5 else TEINTES[COULEUR[i]], k=k) for i in range(16)])
        self.play(FadeIn(g), run_time=0.6)
        t = VMobject(stroke_color=IVOIRE, stroke_width=6, fill_opacity=0).set_points_as_corners([k * q for a, b in cotes(REGIONS[5]) for q in frontiere(a, b)]).set_glow(0.25, 0.5)
        self.add_sound("cloche 2")
        self.play(Create(t), run_time=1.2)
        self.wait(3.2)
