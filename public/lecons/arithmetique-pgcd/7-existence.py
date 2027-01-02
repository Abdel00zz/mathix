#! description {La droite d'équation 15x + 20y = 7 sur une grille de points entiers. Un curseur la parcourt sans toucher un point. Elle se trouve entre les droites 15x + 20y = 5 et 15x + 20y = 10, qui, elles, passent par des points.}
class Existence(Scene):
    def construct(self):
        U = 0.62
        O = p(0, 0)
        P = lambda x, y: O + U * p(x, y)
        def droite(c, couleur, e=FORT):
            f = lambda x: (c - 15 * x) / 20
            return segment(P(-5.6, f(-5.6)), P(5.6, f(5.6)), couleur, e).couche("courbe")
        self.next_section("La droite $15x+20y=7$ passe-t-elle par un point à coordonnées entières ?")
        grille = papier(O, (-6, 6), (-5, 5), U, U, 2, 2)
        pts = reseau(P, range(-5, 6), range(-4, 5), GRIS, 0.055)
        d7 = droite(7, CORAIL)
        self.add_sound("souffle 2")
        self.play(FadeIn(grille), FadeIn(pts), run_time=0.8)
        self.play(Create(d7), run_time=0.8)
        quoi = VGroup(Dot(P(3.5, 2.5), radius=0.62, color=NUIT, fill_opacity=0.9).set_z_index(5), mystere(OR, P(3.5, 2.5), 64))
        self.play(FadeIn(quoi), run_time=0.3)
        self.wait(2.1)

        self.next_section("Parcourons-la : elle passe entre les points, sans jamais en toucher un seul.")
        t = ValueTracker(-5.2)
        f = lambda x: (7 - 15 * x) / 20
        curseur = always_redraw(lambda: VGroup(Circle(radius=0.3, color=OR, stroke_width=CONSTRUIT).move_to(P(t.get_value(), f(t.get_value()))), point(P(t.get_value(), f(t.get_value())), OR, 0.07)))
        self.play(FadeOut(quoi), FadeIn(curseur), run_time=0.4)
        self.add_sound("glisse 1 8 3.4")
        self.play(t.animate.set_value(5.2), run_time=3.4, rate_func=DOUX)
        self.wait(1.0)

        self.next_section("En effet, $15x+20y=5(3x+4y)$ est un multiple de $5$. Mais $7$ n’en est pas un.")
        # On s'approche : deux droites voisines passent, elles, par des points.
        curseur.clear_updaters()
        V = 1.45
        Q = lambda x, y: V * p(x, y)
        f = lambda c, x: (c - 15 * x) / 20
        pres = lambda c, couleur, e: segment(Q(-2.35, f(c, -2.35)), Q(2.35, f(c, 2.35)), couleur, e).couche("courbe")
        d5, d7, d10 = pres(5, CIEL, TRAIT), pres(7, CORAIL, FORT), pres(10, CIEL, TRAIT)
        self.play(*[FadeOut(o, scale=1.8) for o in self.mobjects], run_time=0.5)
        self.play(FadeIn(papier(ORIGIN, (-2.4, 2.4), (-2.1, 2.1), V, V, 1, 1)), FadeIn(reseau(Q, range(-2, 3), range(-2, 3), GRIS, 0.08)), FadeIn(d7), FadeIn(nom("7", CORAIL, Q(2.35, f(7, 2.35)) + p(0.26, -0.06), 40)), run_time=0.6)
        self.add_sound("corde 4")
        self.play(FadeIn(d5), FadeIn(d10), FadeIn(nom("5", CIEL, Q(-1.75, f(5, -1.75)) + p(-0.2, -0.34), 40)), FadeIn(nom("10", CIEL, Q(-1.35, f(10, -1.35)) + p(0.3, 0.3), 40)), run_time=0.6)
        self.add_sound("cloche 5")
        self.play(*[FadeIn(point(Q(x, y), OR, 0.13), scale=0.4) for x, y in ((-1, 1), (-2, 2), (2, -1))], run_time=0.5)
        self.wait(2.7)

        self.next_section(r"\propriete{L’équation $ax+by=c$ a des solutions dans $\mathbb Z^2$ si, et seulement si, $a\wedge b$ \textbf{divise} $c$.}")
        self.add_sound("accord 4")
        self.play(d7.animate.set_opacity(0.3), run_time=0.6)
        self.wait(4.0)

        self.next_section(r"\application{L’équation $54x+21y=906$ a-t-elle des solutions entières ?}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.4)
        # Le rectangle du début revient, pavé par ses carrés de côté 3.
        u, x0, y0 = 0.12, -3.24, 0.2
        rect = VGroup(Rectangle(width=54 * u, height=21 * u, color=IVOIRE, stroke_width=TRAIT, fill_color=OR, fill_opacity=0.16).move_to(p(0, y0 + 10.5 * u)), quadrille(x0, y0, 54 * u, 21 * u, 3 * u, OR, 1.6, 0.7))
        self.add_sound("corde 3")
        self.play(FadeIn(rect), FadeIn(nom("54", CIEL, p(0, y0 + 21 * u + 0.32))), FadeIn(nom("21", OR, p(x0 - 0.34, y0 + 10.5 * u))), run_time=0.7)
        self.wait(1.7)
        self.next_section(r"\ligne[On a]{54\wedge21=3}{C’est le côté du plus grand carré.}")
        trois = tuile(3, OR, p(-1.9, -1.5), 1.15, 1.1, 58, 0.34)
        self.add_sound("cloche 3")
        self.play(FadeIn(trois, shift=0.4 * DOWN), run_time=0.6, rate_func=VIF)
        self.wait(2.1)
        self.next_section(r"\ligne[Or]{906=3\times302}{}")
        neuf = tuile(906, CORAIL, p(1.5, -1.5), 1.9, 1.1, 58)
        self.add_sound("goutte 5")
        self.play(FadeIn(neuf), FadeIn(fleche(p(-1.15, -1.5), p(0.4, -1.5), GRIS, TRAIT)), run_time=0.6)
        self.wait(1.9)
        self.next_section(r"\resultat[Donc]{elle a des solutions entières}{Reste à les trouver toutes.}")
        self.add_sound("accord 4")
        self.wait(2.8)
