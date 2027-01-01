#! description {D'un point partent plusieurs segments vers un plan : le plus court est perpendiculaire au plan. Un point glisse dans le plan, et la hauteur mesurée le long du vecteur normal ne change pas.}
class Distance(Scene):
    def construct(self):
        k = TOUT
        N = unite(NORMAL)
        H, W = CONTACT, CENTRE
        e1, e2 = TRAVERS, -1 * PENTE
        S = Espace(p(-0.8, -0.6) * k, 0.98 * k, -8, 20, H)
        nappe = plan3(S, H, e1, e2, 2.5, 2.3)
        omega = VGroup(point3(S, W, IVOIRE), nom(r"\Omega", IVOIRE, S.ici(W) + p(0.16, 0.34)))
        autres = VGroup(*[droite3(S, W, H + a * e1 + b * e2, GRIS, CONSTRUIT) for a, b in ((-1.9, 0.6), (1.7, 1.2), (-0.9, -1.7), (1.4, -1.3))], *[point3(S, H + a * e1 + b * e2, GRIS, 0.06) for a, b in ((-1.9, 0.6), (1.7, 1.2), (-0.9, -1.7), (1.4, -1.3))])
        haut = VGroup(droite3(S, W, H, OR, FORT), droit3(S, H, N, e2, OR, 0.34, TRAIT))
        pied = lettre3(S, "H", CORAIL, H, p(-0.3, -0.18))
        self.next_section("La distance de $\\Omega$ au plan est le plus court chemin : la longueur $\\Omega H$, perpendiculaire au plan.")
        self.add_sound("corde 2")
        self.play(FadeIn(nappe), FadeIn(omega), run_time=0.6)
        for j in range(4):
            self.add_sound(f"goutte {j + 1}")
            self.play(FadeIn(autres[j]), FadeIn(autres[j + 4]), run_time=0.3)
        self.add_sound("cloche 5")
        self.play(FadeIn(haut), FadeIn(pied), run_time=0.6)
        self.bring_to_front(omega)
        self.wait(2.8)

        t = ValueTracker(0.0)

        def M():
            s = t.get_value()
            return H + (0.4 + 1.5 * np.cos(s)) * e1 + 1.5 * np.sin(s) * e2

        def mesure():
            m = M()
            h = m + 3 * N
            return VGroup(fleche3(S, m, W, VIOLET, FORT), droite3(S, m, h, OR, FORT), tirets3(S, h, W), droit3(S, h, -1 * N, W - h, GRIS, 0.26), lettre3(S, "M", CORAIL, m, p(0.02, -0.38)))
        self.next_section("On ne connaît pas $H$. Mais pour tout point $M$ du plan, la projection de $\\overrightarrow{M\\Omega}$ sur $\\vec n$ mesure $\\Omega H$.")
        self.play(FadeOut(autres), run_time=0.3)
        vif = always_redraw(mesure)
        self.add_sound("goutte 4")
        self.play(FadeIn(vif), run_time=0.5)
        self.bring_to_front(omega)
        self.add_sound("glisse 2 5 3")
        self.play(t.animate.set_value(3.9), run_time=3.4, rate_func=DOUX)
        self.wait(1.4)

        self.next_section("Donc $\\Omega H=\\dfrac{\\lvert\\vec n\\cdot\\overrightarrow{M\\Omega}\\rvert}{\\lVert\\vec n\\rVert}$. Avec les coordonnées, le point $M$ disparaît du calcul.")
        self.add_sound("accord 2")
        self.wait(4.2)

        self.next_section(r"\propriete{La \textbf{distance} de $A$ au plan $(P):ax+by+cz+d=0$ est : $\dfrac{\lvert ax_A+by_A+cz_A+d\rvert}{\sqrt{a^2+b^2+c^2}}$.}")
        self.add_sound("accord 4")
        self.play(FadeOut(vif), run_time=0.4)
        self.wait(5.0)

        self.next_section(r"\attention{La constante $d$ n’entre \textbf{pas} sous la racine. Et la valeur absolue est obligatoire.}")
        self.add_sound("grave")
        self.wait(4.2)

        self.next_section(r"\application{Calculer la distance de $\Omega(2\,;3\,;4)$ au plan $(P):x+2y+2z-7=0$.}")
        self.add_sound("goutte 3")
        self.wait(2.8)
        self.next_section(r"\ligne[On a]{\Omega H=\dfrac{\lvert 2+2\times3+2\times4-7\rvert}{\sqrt{1^2+2^2+2^2}}}{En haut, les coordonnées du point. En bas, la norme du vecteur normal.}")
        self.add_sound("goutte 4")
        self.wait(3.6)
        self.next_section(r"\ligne{=\dfrac{9}{3}}{}")
        self.add_sound("goutte 5")
        self.wait(1.5)
        self.next_section(r"\resultat{=3}{C’est le rayon de la bille.}")
        self.add_sound("accord 3")
        self.play(FadeIn(nom("3", OR, S.ici(0.5 * (W + H)) + p(0.26, -0.12))), run_time=0.4)
        self.wait(2.2)
