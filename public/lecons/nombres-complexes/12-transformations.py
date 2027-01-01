#! description {Un drapeau glisse, puis grandit autour d'un point, puis tourne autour de ce point. Le triangle du début revient : son deuxième sommet tourne autour du premier et donne le troisième.}
class Transformations(Scene):
    def construct(self):
        k = TOUT
        U, O = 0.95 * k, p(-2.4, -2.3) * k

        def ici(x, y):
            return O + U * p(x, y)
        plan = feuille(O, -0.5, 6, -0.5, 5, U)
        forme = [(0, 0), (0, 1.5), (1.05, 1.15), (0, 0.8)]

        def drapeau(f, couleur, clair=0.3):
            """Un drapeau dessiné à travers une transformation f de l'affixe (x, y)."""
            P = [f(*q) for q in forme]
            return VGroup(plein([P[1], P[2], P[3]], couleur, clair).couche("aire"), segment(P[0], P[1], couleur, FORT), segment(P[1], P[2], couleur, TRAIT), segment(P[2], P[3], couleur, TRAIT))

        # La translation : tous les points reçoivent le même déplacement.
        s = ValueTracker(0.0)
        self.next_section("Ajouter $b$ à tous les points fait glisser la figure. C’est une translation : $z'=z+b$.")
        self.play(FadeIn(plan), run_time=0.4)
        self.add_sound("goutte 3")
        self.play(FadeIn(drapeau(lambda x, y: ici(1 + x, 0.5 + y), GRIS, 0.16)), run_time=0.5)
        glisse = always_redraw(lambda: drapeau(lambda x, y: ici(1 + x + 3 * s.get_value(), 0.5 + y + 2 * s.get_value()), CIEL))
        self.add(glisse)
        self.wait(0.6)
        self.add_sound("glisse 2 5 1.6")
        self.play(s.animate.set_value(1), run_time=1.7, rate_func=DOUX)
        self.play(FadeIn(fleche(ici(1, 0.5), ici(4, 2.5), OR, FORT)), FadeIn(nom("b", OR, ici(2.5, 1.5) + p(0.16, -0.34))), run_time=0.5)
        self.wait(1.8)

        # Un centre : la flèche qui compte part de lui.
        W = ici(1, 1)
        M = (1.0 + 1.0, 1.0 + 1.5)
        self.next_section("Choisissons un centre $\\Omega(\\omega)$. La flèche de $\\Omega$ à $M(z)$ a pour affixe $z-\\omega$.")
        self.play(*[FadeOut(x) for x in self.mobjects if x is not plan], run_time=0.4)
        g, th = ValueTracker(1.0), ValueTracker(0.0)

        def agit(x, y):
            """Le drapeau est posé en Omega + (1, 0) ; on multiplie la flèche issue de Omega."""
            v = U * p(1 + x, y)
            co, si = np.cos(th.get_value()), np.sin(th.get_value())
            return W + g.get_value() * p(co * v[0] - si * v[1], si * v[0] + co * v[1])
        depart = drapeau(agit, GRIS, 0.16)
        vif = always_redraw(lambda: drapeau(agit, CIEL))
        bras = always_redraw(lambda: VGroup(fleche(W, agit(0, 1.5), OR, FORT), point(agit(0, 1.5))))
        centre = lettre(r"\Omega", IVOIRE, W, p(-0.24, -0.3))
        self.add_sound("goutte 4")
        self.play(FadeIn(vif), FadeIn(centre), run_time=0.5)
        self.add_sound("corde 5")
        nm = nom("M", CORAIL, agit(0, 1.5) + p(-0.16, 0.34))
        self.play(FadeIn(bras), FadeIn(nm), run_time=0.6)
        self.wait(2.6)

        self.next_section("Multiplions ces flèches par un réel $k$ : la figure grandit ou rétrécit. C’est une homothétie.")
        self.add(depart)
        self.bring_to_front(vif, bras, centre)
        self.play(FadeOut(nm), run_time=0.2)
        self.add_sound("glisse 3 6 1.6")
        self.play(g.animate.set_value(2), run_time=1.7, rate_func=DOUX)
        self.wait(1.0)
        self.add_sound("glisse 6 2 1.4")
        self.play(g.animate.set_value(0.6), run_time=1.6, rate_func=DOUX)
        self.wait(0.9)

        self.next_section("Multiplions-les par $e^{i\\theta}$ : la figure tourne autour de $\\Omega$. C’est une rotation.")
        self.play(g.animate.set_value(1), run_time=0.7, rate_func=DOUX)
        a0 = np.arctan2(1.5, 1)
        tour = always_redraw(lambda: arc(W, 0.9 * k, a0, a0 + th.get_value(), CORAIL))
        avant = VGroup(fleche(W, agit(0, 1.5), OR, FORT).set_opacity(0.45), point(agit(0, 1.5), GRIS, 0.08), nom("M", GRIS, agit(0, 1.5) + p(0.1, 0.34)))
        self.play(FadeIn(avant), run_time=0.3)
        self.bring_to_front(vif, bras, centre)
        self.add(tour)
        self.add_sound("glisse 2 6 2")
        self.play(th.animate.set_value(70 * D), run_time=2.0, rate_func=DOUX)
        self.play(FadeIn(nom(r"\theta", CORAIL, polaire(1.2 * k, a0 + 35 * D, W))), FadeIn(nom("M'", CORAIL, agit(0, 1.5) + p(-0.3, 0.22))), run_time=0.3)
        self.wait(1.4)

        self.next_section(r"\propriete{On multiplie la flèche qui part \textbf{du centre} : $z'-\omega=k(z-\omega)\quad\text{ou}\quad z'-\omega=e^{i\theta}(z-\omega)$.}")
        self.add_sound("accord 4")
        self.wait(5.4)

        # Le triangle du début, enfin résolu.
        V, E = 1.15 * k, p(-1.75, -1.75) * k
        A, B, C = equilateral(E, V)
        r, t = np.linalg.norm(B - A), ValueTracker(0.0)
        self.next_section("Revenons au triangle du début. $B$ tourne autour de $A$, d’un angle de $\\dfrac{\\pi}{3}$ : il arrive en $C$.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.play(FadeIn(feuille(E, -1, 4, -1, 4, V)), FadeIn(graduation(E, p(0, 3 * V), "3i", sous=False)), FadeIn(segment(A, B, IVOIRE, TRAIT)), FadeIn(VGroup(lettre("A", IVOIRE, A, p(0.06, -0.36)), lettre("B", IVOIRE, B, p(0.32, 0.14)))), run_time=0.6)
        self.wait(0.6)
        tourne = always_redraw(lambda: VGroup(fleche(A, polaire(r, 45 * D + t.get_value(), A), CIEL, FORT), point(polaire(r, 45 * D + t.get_value(), A)), arc(A, 0.95 * k, 45 * D, 45 * D + t.get_value())))
        self.add(tourne)
        self.add_sound("glisse 2 6 2")
        self.play(t.animate.set_value(60 * D), run_time=2.0, rate_func=DOUX)
        self.play(FadeIn(nom("C", CORAIL, C + p(0.32, 0.24))), FadeIn(tirets(B, C)), FadeIn(nom(r"\dfrac{\pi}{3}", OR, polaire(1.28 * k, 75 * D, A), 26)), run_time=0.4)
        self.wait(1.4)
        self.next_section(r"\application{On donne $A(1)$ et $B(3+2i)$. Calculer l’affixe de $C$.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\ligne[On a]{z_C-z_A=e^{i\frac{\pi}{3}}(z_B-z_A)}{C’est la rotation de centre A.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\ligne{=\left(\dfrac12+i\dfrac{\sqrt3}{2}\right)(2+2i)}{}")
        self.add_sound("goutte 4")
        self.wait(2.6)
        self.next_section(r"\ligne{=(1-\sqrt3)+i(1+\sqrt3)}{On développe, et i au carré vaut moins un.}")
        self.add_sound("goutte 5")
        self.wait(2.8)
        self.next_section(r"\resultat[Donc]{z_C=2-\sqrt3+i(1+\sqrt3)}{On ajoute l’affixe de A, qui vaut un.}")
        self.add_sound("accord 3")
        self.play(FadeIn(plein([A, B, C], CIEL, 0.18).couche("aire")), run_time=0.6)
        self.wait(2.6)

        self.next_section("L’œil aurait répondu $3i$. Le calcul a trouvé le point exact.")
        self.add_sound("accord 5")
        self.play(FadeIn(point(E + p(0, 3 * V), IVOIRE, 0.09)), run_time=0.5)
        self.wait(3.2)
