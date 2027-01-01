#! description {La diagonale d'une boîte se calcule avec deux triangles rectangles : l'un posé au sol, l'autre debout. Puis la distance de deux points.}
class Norme(Scene):
    def construct(self):
        k = TOUT
        x, y, z = 1.7, 2.9, 1.9
        S = Espace(p(-0.5, -0.1) * k, 1.45 * k, 64, 24, 0.5 * p(x, y, z))
        O, A, B, C = ORIGIN, p(x, 0, 0), p(x, y, 0), p(0, y, 0)
        h = p(0, 0, z)
        M = B + h

        def boite():
            g = VGroup(*[tirets3(S, O, q) for q in (A, C, h)])
            for a, b in ((A, B), (B, C), (A, A + h), (B, M), (C, C + h), (A + h, M), (M, C + h), (C + h, h), (h, A + h)):
                g.add(droite3(S, a, b, GRIS, CONSTRUIT))
            return g
        vue = always_redraw(boite)
        diag = always_redraw(lambda: VGroup(fleche3(S, O, M, CIEL), nom("O", IVOIRE, S.ici(O) + p(-0.26, -0.2), PETIT), nom("M", IVOIRE, S.ici(M) + p(0.16, 0.32), PETIT)))
        cotes = always_redraw(lambda: VGroup(nom("x", VIOLET, S.ici(0.5 * A) + p(-0.24, 0.16)), nom("y", ROSE, S.ici(0.5 * (A + B)) + p(0, -0.34)), nom("z", OR, S.ici(0.5 * (B + M)) + p(0.3, 0))))
        self.next_section("Cette boîte a pour dimensions $x$, $y$ et $z$. Combien mesure sa grande diagonale ?")
        self.add_sound("corde 2")
        self.play(FadeIn(vue), FadeIn(cotes), run_time=0.7)
        self.add_sound("cloche 4")
        self.play(FadeIn(diag), run_time=0.5)
        self.add_sound("glisse 2 4 2")
        self.play(S.az.animate.set_value(30), S.el.animate.set_value(20), run_time=2.0, rate_func=DOUX)
        self.wait(1.6)

        self.next_section("Au sol, le triangle est rectangle : $OB^2=x^2+y^2$.")
        self.add_sound("goutte 3")
        sol = VGroup(plein([S.ici(q) for q in (O, A, B)], VIOLET, 0.24).couche("aire"), droite3(S, O, A, VIOLET, TRAIT), droite3(S, A, B, ROSE, TRAIT), droite3(S, O, B, IVOIRE, TRAIT), droit3(S, A, O - A, B - A), nom("B", IVOIRE, S.ici(B) + p(0.2, -0.26), PETIT))
        self.play(FadeIn(sol), run_time=0.6)
        self.bring_to_front(diag)
        self.wait(3.2)

        self.next_section("Debout, le triangle $OBM$ l’est aussi : on ajoute $z^2$.")
        self.add_sound("goutte 5")
        self.play(FadeIn(VGroup(plein([S.ici(q) for q in (O, B, M)], OR, 0.2).couche("aire"), droite3(S, B, M, OR, TRAIT), droit3(S, B, O - B, M - B))), run_time=0.6)
        self.bring_to_front(diag)
        self.wait(3.0)

        self.next_section(r"\propriete{Dans un repère orthonormé, la \textbf{norme} de $\vec u(x\,;y\,;z)$ est : $\lVert\vec u\rVert=\sqrt{x^2+y^2+z^2}$.}")
        self.add_sound("accord 4")
        self.wait(4.4)

        T = Espace(p(-0.5, -0.9) * k, 1.25 * k, 30, 20)
        P, Q = p(3, 0, 1), p(1, 2, 2)
        R1, R2 = p(1, 0, 1), p(1, 2, 1)
        self.next_section(r"\propriete{La \textbf{distance} de $A$ à $B$ est la norme de $\overrightarrow{AB}$ : $AB=\sqrt{(x_B-x_A)^2+(y_B-y_A)^2+(z_B-z_A)^2}$.}")
        effacer(self)
        self.add_sound("goutte 3")
        self.play(FadeIn(axes3(T, 3.2, 3.0, 2.6, False)), run_time=0.5)
        self.play(FadeIn(VGroup(lettre3(T, "A", IVOIRE, P, p(-0.34, 0.0)), lettre3(T, "B", IVOIRE, Q, p(0.3, 0.14)))), FadeIn(fleche3(T, P, Q, CIEL, FORT)), run_time=0.5)
        self.add_sound("accord 3")
        self.wait(4.4)
        self.next_section(r"\application{On donne $A(3\,;0\,;1)$ et $B(1\,;2\,;2)$. Calculer $AB$.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\ligne[On a]{\overrightarrow{AB}(-2\,;2\,;1)}{L’arrivée moins le départ, coordonnée par coordonnée.}")
        self.add_sound("goutte 4")
        self.play(FadeIn(VGroup(droite3(T, P, R1, VIOLET, TRAIT), nom("-2", VIOLET, T.ici(0.5 * (P + R1)) + p(-0.3, 0.2), PETIT), droite3(T, R1, R2, ROSE, TRAIT), nom("2", ROSE, T.ici(0.5 * (R1 + R2)) + p(0, -0.32), PETIT), droite3(T, R2, Q, OR, TRAIT), nom("1", OR, T.ici(0.5 * (R2 + Q)) + p(0.24, -0.04), PETIT))), run_time=0.6)
        self.wait(2.4)
        self.next_section(r"\ligne[Donc]{AB=\sqrt{(-2)^2+2^2+1^2}=\sqrt9}{}")
        self.add_sound("goutte 5")
        self.wait(2.2)
        self.next_section(r"\resultat{=3}{}")
        self.add_sound("accord 3")
        self.wait(1.8)
