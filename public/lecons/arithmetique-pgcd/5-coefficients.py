#! description {L'équation 1452u + 161v = 1, avec deux cases vides. Trois divisions descendent jusqu'au reste 1. Puis les lignes s'allument de bas en haut, et les cases reçoivent 54 et -487.}
class Coefficients(Scene):
    def construct(self):
        y = 2.25
        def equation(u=None, v=None):
            T = VGroup(tuile(1452, CIEL, p(-2.95, y), 1.15, 0.7, 36), tuile(u if u is not None else "", MAUVE, p(-1.5, y), 1.0, 0.7, 36, 0.2 if u is None else 0.4), signe("+", p(-0.72, y)), tuile(161, OR, p(0.1, y), 1.0, 0.7, 36), tuile(v if v is not None else "", MAUVE, p(1.52, y), 1.2, 0.7, 36, 0.2 if v is None else 0.4), signe("=", p(2.45, y)), tuile(1, CORAIL, p(3.15, y), 0.72, 0.7, 36))
            return T.add(signe(r"\times", p(-2.17, y), 30), signe(r"\times", p(0.76, y), 30))
        self.next_section("Ici, $1452$ et $161$ sont premiers entre eux. Comment trouver $u$ et $v$ ?")
        E = equation()
        q1, q2 = mystere(MAUVE, p(-1.5, y), 38), mystere(MAUVE, p(1.52, y), 38)
        self.add_sound("corde 3")
        self.play(FadeIn(E), FadeIn(nom("u", MAUVE, p(-1.5, y + 0.72), 40)), FadeIn(nom("v", MAUVE, p(1.52, y + 0.72), 40)), run_time=0.7)
        self.play(FadeIn(q1), FadeIn(q2), run_time=0.4)
        self.wait(2.6)

        self.next_section("On descend d’abord avec Euclide. Les restes sont $3$, $2$, puis $1$.")
        Y = [0.85, -0.2, -1.25]
        L = [division(1452, 161, 9, 3, Y[0], 0, 1.2, 0.72, 38), division(161, 3, 53, 2, Y[1], 0, 1.2, 0.72, 38), division(3, 2, 1, 1, Y[2], 0, 1.2, 0.72, 38)]
        for k, l in enumerate(L):
            self.add_sound("goutte %d" % (7 - 2 * k))
            depart = [ReplacementTransform(L[k - 1][2].copy(), l[0]), ReplacementTransform(L[k - 1][6].copy(), l[2])] if k else [FadeIn(l[0]), FadeIn(l[2])]
            self.play(*depart, run_time=0.55, rate_func=LENT)
            self.play(FadeIn(VGroup(l[1], *l[3:]), shift=0.15 * UP), run_time=0.4)
        self.wait(1.7)

        self.next_section(r"\application{Écrire $1$ sous la forme $1452u+161v$.}")
        self.add_sound("corde 2")
        self.wait(2.4)
        self.next_section(r"\ligne[On a]{1=3-2\times1}{On part de la dernière ligne, celle du reste un.}")
        cadre = anneau(p(0, Y[2]), 6.1, 0.72, CORAIL)
        self.add_sound("goutte 3")
        self.play(FadeIn(cadre), run_time=0.5)
        self.wait(2.1)
        self.next_section(r"\ligne{=3-(161-3\times53)}{La ligne du dessus donne la valeur de deux.}")
        self.add_sound("goutte 5")
        self.play(cadre.animate.move_to(p(0, Y[1])), run_time=0.8, rate_func=LENT)
        self.wait(2.1)
        self.next_section(r"\ligne{=3\times54-161}{On regroupe les trois, sans calculer le produit.}")
        # Un 3, puis 53 autres : 54 en tout.
        cu = tuile("1+53=54", MAUVE, p(-1.95, -2.65), 2.3, 0.78, 38)
        self.add_sound("goutte 6")
        self.play(FadeIn(cu, shift=0.2 * UP), run_time=0.6, rate_func=VIF)
        self.wait(2.4)
        self.next_section(r"\ligne{=(1452-161\times9)\times54-161}{La première ligne donne la valeur de trois.}")
        self.add_sound("goutte 8")
        self.play(cadre.animate.move_to(p(0, Y[0])), run_time=0.8, rate_func=LENT)
        cv = tuile(r"-9\times54-1=-487", MAUVE, p(1.35, -2.65), 3.7, 0.78, 38)
        self.play(FadeIn(cv, shift=0.2 * UP), run_time=0.5, rate_func=VIF)
        self.wait(1.9)
        self.next_section(r"\resultat{1=1452\times54+161\times(-487)}{}")
        F = equation(54, -487)
        self.add_sound("accord 4")
        self.play(FadeOut(q1), FadeOut(q2), FadeOut(E[1]), FadeOut(E[4]), ReplacementTransform(cu.copy(), F[1]), ReplacementTransform(cv.copy(), F[4]), cadre.animate.move_to(p(-0.01, y)).stretch_to_fit_width(7.3).set_color(OR), run_time=1.0, rate_func=LENT)
        self.wait(3.0)
