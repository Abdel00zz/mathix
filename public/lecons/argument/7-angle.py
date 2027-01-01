#! description {Deux vecteurs partent du même point. Chacun a sa direction, mesurée depuis l'horizontale. L'écart des deux directions est leur angle. Puis un des vecteurs tourne : les points s'alignent, ou l'angle devient droit.}
class AngleDeDeuxVecteurs(Scene):
    def construct(self):
        k = TOUT
        U = 1.0 * k
        O = p(-2, -2.2) * k

        def ici(x, y):
            return O + U * p(x, y)
        plan = feuille(O, -0.5, 5, -0.5, 5, U)
        A, B, C = ici(1, 1), ici(4, 2), ici(2, 4)
        a, b = np.arctan2(1, 3), np.arctan2(3, 1)
        vb, vc = fleche(A, B, CIEL, FORT), fleche(A, C, VIOLET, FORT)
        nb = VGroup(point(B, IVOIRE), nom("B", IVOIRE, B + p(0.32, 0.08)))
        nc = VGroup(point(C, IVOIRE), nom("C", IVOIRE, C + p(0.12, 0.34)))
        na = VGroup(point(A, IVOIRE), nom("A", IVOIRE, A + p(-0.24, -0.22)))

        self.next_section("Deux vecteurs partent de $A$. Chacun a sa direction : $\\alpha$ pour $\\overrightarrow{AB}$, $\\beta$ pour $\\overrightarrow{AC}$.")
        self.play(FadeIn(plan), FadeIn(na), run_time=0.6)
        sol = tirets(A, A + p(3.6 * k, 0))
        self.add_sound("corde 3")
        self.play(FadeIn(vb), FadeIn(nb), FadeIn(sol), run_time=0.6)
        aa = VGroup(arc(A, 1.95 * k, 0, a, CIEL), nom(r"\alpha", CIEL, polaire(2.22 * k, 0.5 * a, A)))
        self.play(FadeIn(aa), run_time=0.5)
        self.wait(0.5)
        self.add_sound("corde 5")
        self.play(FadeIn(vc), FadeIn(nc), run_time=0.6)
        ab = VGroup(arc(A, 1.4 * k, 0, b, VIOLET), nom(r"\beta", VIOLET, polaire(1.68 * k, 0.62 * b, A)))
        self.play(FadeIn(ab), run_time=0.5)
        self.wait(2.2)

        self.next_section("De $\\overrightarrow{AB}$ vers $\\overrightarrow{AC}$, l’angle est la différence $\\beta-\\alpha$.")
        ang = angle(A, 0.85 * k, a, b, OR, FORT, 0.3)
        self.add_sound("cloche 4")
        self.play(FadeIn(ang), run_time=0.7)
        self.wait(3.2)

        self.next_section("Or une différence d’arguments est l’argument d’un quotient.")
        self.play(FadeOut(aa), FadeOut(ab), FadeOut(sol), run_time=0.6)
        self.add_sound("goutte 5")
        self.wait(2.8)

        self.next_section(r"\propriete{Un argument du quotient donne l’angle : $(\overrightarrow{AB}\,;\overrightarrow{AC})\equiv\arg\left(\dfrac{z_C-z_A}{z_B-z_A}\right)\ [2\pi]$.}")
        self.add_sound("accord 4")
        self.play(Indicate(ang, scale_factor=1.06, color=OR), run_time=1.2)
        self.wait(4.6)

        self.next_section(r"\attention{Le vecteur \textbf{d’arrivée} est au numérateur. Le vecteur de départ est au dénominateur.}")
        self.add_sound("goutte 3")
        self.play(vb.animate.set_opacity(0.35), run_time=0.4)
        self.play(vb.animate.set_opacity(1), vc.animate.set_opacity(0.35), run_time=0.8)
        self.play(vc.animate.set_opacity(1), run_time=0.4)
        self.wait(3.4)

        self.next_section("Le quotient est réel : l’angle est nul ou plat, donc $A$, $B$ et $C$ sont alignés.")
        t, r = ValueTracker(b), ValueTracker(np.sqrt(10) * U)
        bras = always_redraw(lambda: VGroup(fleche(A, polaire(r.get_value(), t.get_value(), A), VIOLET, FORT), point(polaire(r.get_value(), t.get_value(), A), IVOIRE),
                                            nom("C", IVOIRE, polaire(r.get_value(), t.get_value(), A) + 0.34 * normale(polaire(1, t.get_value())))))
        cur = always_redraw(lambda: angle(A, 0.85 * k, a, t.get_value(), OR, FORT, 0.3))
        self.remove(vc, nc, ang)
        self.add(cur, bras)
        self.bring_to_front(na)
        self.add_sound("glisse 6 2 1.8")
        self.play(t.animate.set_value(a), r.animate.set_value(1.9 * U), run_time=1.8, rate_func=DOUX)
        self.add_sound("cloche 3")
        self.wait(2.6)

        self.next_section("Le quotient est imaginaire pur : l’angle en $A$ est droit.")
        self.add_sound("glisse 2 7 2")
        self.play(t.animate.set_value(a + PI / 2), r.animate.set_value(np.sqrt(10) * U), run_time=2.0, rate_func=DOUX)
        self.remove(cur)
        self.add_sound("cloche 6")
        u = unite(B - A)
        self.play(FadeIn(angle_droit(A, u, normale(u), OR, 0.36)), run_time=0.4)
        self.wait(2.2)
