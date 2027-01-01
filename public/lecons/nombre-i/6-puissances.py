#! description {En multipliant par i encore et encore, un point parcourt quatre places et recommence. Le compteur des puissances avance avec lui.}
class Puissances(Scene):
    def construct(self):
        c = ou((2.1, -0.1), (0, -1.15))
        R = 2.2 if HAUT else 2.35
        n = ValueTracker(0)

        def pos(t, r=R):
            return c + r * p(np.cos(t * PI / 2), np.sin(t * PI / 2))

        axes = VGroup(Line(c + p(-3.5, 0), c + p(3.5, 0), color=GRIS, stroke_width=3), Line(c + p(0, -3.2), c + p(0, 3.2), color=GRIS, stroke_width=3))
        rond = Circle(radius=R, color="#6E8BAB", stroke_width=3).move_to(c)
        fleche = always_redraw(lambda: rayon(c, pos(n.get_value()), CIEL, 8))
        noms = VGroup(ecrit("1", 68, OR, c + p(R + 0.40, 0.38)), ecrit("i", 70, CIEL, c + p(0.36, R + 0.40)),
                      ecrit("-1", 64, CORAIL, c + p(-R - 0.62, 0.38)), ecrit("-i", 64, MAUVE, c + p(0.5, -R - 0.40)))
        points = VGroup(*[etoile(pos(k), [OR, CIEL, CORAIL, MAUVE][k], 0.12) for k in range(4)])
        self.add(axes, rond, points[0], noms[0], fleche)

        self.next_section("Partons de $1$ et multiplions par $i$, encore et encore.")
        self.wait(1.2)
        lignes = VGroup()
        for k, s in ((1, "i^1 = i"), (2, "i^2 = -1"), (3, "i^3 = -i"), (4, "i^4 = 1")):
            ici = ou((-3.7, 3.0 - 1.15 * k), (-1.75 if k % 2 else 1.75, 3.6 if k < 3 else 2.65))
            ligne = ecrit(s, 74, [OR, CIEL, CORAIL, MAUVE][k % 4], ici)
            lignes.add(ligne)
            ajout = [GrowFromCenter(points[k]), FadeIn(noms[k])] if k < 4 else []
            self.play(n.animate.set_value(k), run_time=0.9, rate_func=DOUX)
            self.add_sound(f"cloche {[1, 3, 4, 5, 6][k]}")
            self.play(FadeIn(ligne, shift=0.2 * RIGHT), *ajout, run_time=0.4)
            self.wait(0.45)

        self.next_section("À la quatrième, nous revoici en $1$. Tout recommence.")
        o = onde(pos(0), OR)
        self.play(o.animate.scale(3.2).set_stroke(opacity=0), run_time=0.8)
        self.remove(o)
        self.add_sound("glisse 1 6 2.2")
        self.play(n.animate.set_value(8), run_time=2.2, rate_func=DOUX)
        self.wait(0.8)

        self.next_section(r"\propriete{$i^4=1$. Pour calculer $i^n$, seul compte le reste de la division de $n$ par $4$.}")
        self.add_sound("accord 4")
        self.play(lignes[3].animate.scale(1.25), run_time=0.7)
        self.wait(4.6)
        self.play(lignes[3].animate.scale(0.8), run_time=0.4)

        self.next_section(r"\application{Calculons $i^{10}$. On divise : $10=4\times 2+2$.}")
        n.set_value(0)
        compte = always_redraw(lambda: ecrit(rf"i^{{{int(round(n.get_value()))}}}", 170, IVOIRE, ou((-3.7, 1.6), (-2.1, 3.0))))
        partage = MathTex("10", "=", "4", r"\times 2", "+", "2", font_size=58, color=IVOIRE).move_to(ou((-3.7, -0.4), (1.45, 3.5)))
        partage[5].set_color(CORAIL)
        ruban = always_redraw(lambda: ParametricFunction(lambda t: pos(t, 0.60 + 0.13 * t), t_range=[0, max(0.02, n.get_value())], color=OR, stroke_width=5))
        self.play(FadeOut(lignes), FadeIn(compte), FadeIn(partage, shift=0.2 * UP), run_time=0.7)
        self.add(ruban)
        self.wait(1.6)

        self.next_section("Deux tours complets ne changent rien. Il reste deux quarts de tour.")
        self.add_sound("glisse 1 6 1.4")
        self.play(n.animate.set_value(4), run_time=1.4, rate_func=DOUX)
        self.add_sound("glisse 1 6 1.4")
        self.play(n.animate.set_value(8), run_time=1.4, rate_func=DOUX)
        for k in (9, 10):
            self.wait(0.25)
            self.add_sound(f"cloche {k - 6}")
            self.play(n.animate.set_value(k), run_time=0.8, rate_func=DOUX)
        self.wait(0.6)

        self.next_section("Donc $i^{10}=i^2=-1$.")
        fin = ecrit(r"i^{10} = -1", 84, CORAIL, ou((-3.7, -1.9), (1.45, 2.45)))
        o = onde(pos(2), CORAIL)
        self.add_sound("accord 3")
        self.play(Write(fin), o.animate.scale(3.2).set_stroke(opacity=0), run_time=1.0)
        self.remove(o)
        self.wait(2.2)
        self.play(FadeOut(ruban, partage, fin, compte), run_time=0.5)
        self.wait(0.2)
