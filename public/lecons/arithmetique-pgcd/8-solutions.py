#! description {La droite 54x + 21y = 906 sur une grille. Un premier point, (604 ; -1510), est très loin du dessin. On revient par pas réguliers, 7 en abscisse et 18 en ordonnée : les points (2 ; 38), (9 ; 20) et (16 ; 2) s'allument sur la droite.}
class Solutions(Scene):
    def construct(self):
        ux, uy = 0.26, 0.09
        O = p(-2.8, -1.0)
        P = lambda x, y: O + p(x * ux, y * uy)
        f = lambda x: (906 - 54 * x) / 21
        self.next_section("Quels sont tous les points entiers de la droite $54x+21y=906$ ?")
        grille = VGroup(papier(O, (-3, 24), (-20, 45), ux, uy, 2, 4), *[nom(str(n), GRIS, P(n, 0) + p(0, -0.27), PETIT) for n in (10, 20)], *[nom(str(n), GRIS, P(0, n) + p(-0.3, 0), PETIT) for n in (20, 40)])
        d = segment(P(-0.6, f(-0.6)), P(23.8, f(23.8)), CIEL, FORT).couche("courbe")
        self.add_sound("souffle 2")
        self.play(FadeIn(grille), run_time=0.7)
        self.play(Create(d), run_time=0.8)
        quoi = mystere(OR, P(16, 31), 70)
        self.play(FadeIn(quoi), run_time=0.3)
        self.wait(2.0)

        self.next_section(r"En remontant Euclide, on trouve $54\times2+21\times(-5)=3$. On multiplie tout par $302$.")
        un, deux = tuile(r"(2\,;-5)", MAUVE, p(1.75, 2.55), 1.7, 0.72, 38), tuile(r"(604\,;-1510)", CORAIL, p(1.75, 1.05), 2.75, 0.72, 38)
        self.add_sound("goutte 6")
        self.play(FadeOut(quoi), FadeIn(un), run_time=0.5)
        self.wait(1.5)
        fois = VGroup(fleche(p(1.75, 2.1), p(1.75, 1.5), GRIS, TRAIT, 0.22), nom(r"\times302", GRIS, p(2.45, 1.8)))
        self.add_sound("goutte 8")
        self.play(FadeIn(fois), FadeIn(deux, shift=0.3 * DOWN), run_time=0.7, rate_func=VIF)
        self.wait(1.9)

        self.next_section(r"On obtient une première solution : $x_0=604$ et $y_0=-1510$. Elle est très loin du dessin.")
        v = unite(P(24, f(24)) - P(0, f(0)))
        bout = P(23.8, f(23.8))
        loin = VGroup(fleche(bout - 0.02 * v, bout + 0.55 * v, CORAIL, FORT, 0.3), nom(r"(604\,;-1510)", CORAIL, P(14.9, -17)))
        self.add_sound("glisse 5 1 1")
        self.play(FadeOut(un), FadeOut(fois), ReplacementTransform(deux, loin[1]), run_time=1.0, rate_func=LENT)
        self.play(FadeIn(loin[0], shift=-0.4 * v), run_time=0.5, rate_func=VIF)
        self.wait(2.7)

        self.next_section("Pour garder la même somme : si $x$ augmente de $7$, alors $y$ diminue de $18$.")
        S = [(23, -16), (16, 2), (9, 20), (2, 38)]
        mobile = point(bout + 0.5 * v, OR, 0.13)
        self.add_sound("glisse 2 9 1.6")
        self.play(FadeIn(mobile), run_time=0.2)
        astres = VGroup()
        for k, (x, y) in enumerate(S):
            self.play(mobile.animate.move_to(P(x, y)), run_time=0.42, rate_func=DOUX)
            self.add_sound("cloche %d" % (5 + k))
            astres.add(point(P(x, y), OR, 0.13))
            self.add(astres[k])
        self.remove(mobile)
        marche = VGroup(fleche(P(2, 38), P(9, 38), MAUVE, TRAIT, 0.22), fleche(P(9, 38), P(9, 20) + p(0, 0.16), MAUVE, TRAIT, 0.22), nom("+7", MAUVE, P(5.5, 38) + p(0, 0.3)), nom("-18", MAUVE, P(9, 29) + p(0.46, 0)))
        self.play(FadeIn(marche), run_time=0.6)
        self.wait(2.4)

        self.next_section(r"\propriete{Si $d=a\wedge b$ et si $(x_0\,;y_0)$ est une solution, toutes les solutions sont $\left(x_0+\dfrac{b}{d}k\,;y_0-\dfrac{a}{d}k\right)$, avec $k\in\mathbb Z$.}")
        self.add_sound("accord 4")
        self.wait(5.4)

        self.next_section(r"\application{Ici, $\dfrac{21}{3}=7$ et $\dfrac{54}{3}=18$. On écrit tous les couples solutions.}")
        self.add_sound("goutte 4")
        self.wait(3.0)
        self.next_section(r"\resultat[Donc]{(604+7k\,;-1510-18k),\ k\in\mathbb Z}{}")
        self.add_sound("cloche 12")
        ronds = [Circle(radius=0.26, color=CORAIL, stroke_width=CONSTRUIT).move_to(P(x, y)) for x, y in S]
        self.play(*[FadeIn(r, scale=1.6) for r in ronds], run_time=0.6)
        self.wait(3.2)

        self.next_section(r"Trois couples seulement sont positifs : $(2\,;38)$, $(9\,;20)$ et $(16\,;2)$.")
        self.add_sound("accord 5")
        self.play(FadeOut(marche), FadeOut(loin[0]), FadeOut(loin[1]), FadeOut(ronds[0]), FadeOut(astres[0]), FadeIn(plein([P(0, 0), P(24, 0), P(24, 45), P(0, 45)], OR, 0.07).couche("aire")), *[FadeIn(nom(t, IVOIRE, P(x, y) + p(0.78, 0.24), PETIT)) for t, x, y in ((r"(2\,;38)", 2, 38), (r"(9\,;20)", 9, 20), (r"(16\,;2)", 16, 2))], run_time=0.8)
        self.wait(3.4)
