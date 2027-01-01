#! description {Deux flèches partent du même point, et l'angle de l'une à l'autre se mesure. L'une tourne : les points s'alignent, puis l'angle devient droit. Enfin, un point parcourt un arc de cercle sans changer l'angle sous lequel il voit un segment.}
class AngleAlignementCercle(Scene):
    def construct(self):
        k = TOUT
        O = p(-2.2, -2.2) * k

        def ici(x, y):
            return O + k * p(x, y)
        plan = feuille(O, -0.5, 5, -0.5, 5, k)
        A, B, C = ici(1, 1), ici(4, 2), ici(2, 4)
        a, b = np.arctan2(1, 3), np.arctan2(3, 1)
        t, r = ValueTracker(b), ValueTracker(np.sqrt(10) * k)

        def bout():
            return polaire(r.get_value(), t.get_value(), A)
        vb = VGroup(fleche(A, B, CIEL, FORT), lettre("B", IVOIRE, B, p(0.3, 0.1)))
        vc = always_redraw(lambda: VGroup(fleche(A, bout(), VIOLET, FORT), lettre("C", IVOIRE, bout(), 0.36 * normale(polaire(1, t.get_value())))))
        na = lettre("A", IVOIRE, A, p(-0.24, -0.24))

        self.next_section("Deux flèches partent de $A$. Leurs affixes sont $z_B-z_A$ et $z_C-z_A$. Quel est leur angle ?")
        self.play(FadeIn(plan), FadeIn(na), run_time=0.5)
        self.add_sound("corde 3")
        self.play(FadeIn(vb), run_time=0.5)
        self.add_sound("corde 5")
        self.play(FadeIn(vc), run_time=0.5)
        ang = always_redraw(lambda: angle(A, 0.95 * k, a, t.get_value(), OR, FORT, 0.3))
        self.add_sound("cloche 4")
        self.play(FadeIn(ang), FadeIn(nom("?", OR, polaire(1.42 * k, 0.5 * (a + b), A), 42)), run_time=0.5)
        doute = self.mobjects[-1]
        self.wait(2.6)

        self.next_section(r"\propriete{Diviser retranche les angles : $(\overrightarrow{AB}\,;\overrightarrow{AC})\equiv\arg\left(\dfrac{z_C-z_A}{z_B-z_A}\right)\ [2\pi]$.}")
        self.add_sound("accord 4")
        self.play(FadeOut(doute), run_time=0.4)
        self.wait(5.0)

        self.next_section("Si le quotient est réel, l’angle est nul ou plat : $A$, $B$ et $C$ sont alignés.")
        self.add_sound("glisse 6 2 1.8")
        self.play(t.animate.set_value(a), r.animate.set_value(1.9 * k), run_time=1.8, rate_func=DOUX)
        self.add_sound("cloche 3")
        self.wait(2.4)

        self.next_section("S’il est imaginaire pur, l’angle est droit : $(AB)$ et $(AC)$ sont perpendiculaires.")
        self.add_sound("glisse 2 7 2")
        self.play(t.animate.set_value(a + PI / 2), r.animate.set_value(np.sqrt(10) * k), run_time=2.0, rate_func=DOUX)
        u = unite(B - A)
        self.add_sound("cloche 6")
        self.play(FadeOut(ang), FadeIn(angle_droit(A, u, normale(u), OR, 0.34)), run_time=0.4)
        self.wait(2.2)

        # Un exemple complet.
        W, E = 1.35 * k, p(-2.0, -2.2) * k
        A2, B2, C2 = ici2(E, W, 1, 1), ici2(E, W, 3, 2), ici2(E, W, 0, 3)
        u, w = unite(B2 - A2), unite(C2 - A2)
        self.next_section(r"\application{On donne $A(1+i)$, $B(3+2i)$ et $C(3i)$. Quelle est la nature du triangle $ABC$ ?}")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.add_sound("goutte 4")
        self.play(FadeIn(feuille(E, -0.5, 3.5, -0.5, 3.5, W, 0.5)), FadeIn(graduation(E, p(W, 0), "1")), FadeIn(VGroup(plein([A2, B2, C2], CIEL, 0.16).couche("aire"), segment(B2, C2, GRIS, CONSTRUIT), segment(A2, B2, CIEL, FORT), segment(A2, C2, VIOLET, FORT))),
                  FadeIn(VGroup(lettre("A", IVOIRE, A2, p(0.0, -0.36)), lettre("B", IVOIRE, B2, p(0.3, 0.1)), lettre("C", IVOIRE, C2, p(0.28, 0.26)))), run_time=0.7)
        self.wait(2.6)
        self.next_section(r"\ligne[On a]{\dfrac{z_C-z_A}{z_B-z_A}=\dfrac{-1+2i}{2+i}=i}{Le numérateur est i fois le dénominateur.}")
        self.add_sound("goutte 3")
        self.wait(3.2)
        self.next_section(r"\ligne[Or]{$\arg(i)\equiv\dfrac{\pi}{2}\ [2\pi]$ : l’angle en $A$ est droit}{}")
        self.add_sound("cloche 5")
        self.play(FadeIn(angle_droit(A2, u, w, OR, 0.34)), run_time=0.5)
        self.wait(2.2)
        self.next_section(r"\ligne[et]{$|i|=1$ : donc $AC=AB$}{Le module du quotient compare les deux longueurs.}")
        self.add_sound("goutte 5")
        self.play(FadeIn(VGroup(*[segment(0.5 * (A2 + q) - 0.13 * normale(d), 0.5 * (A2 + q) + 0.13 * normale(d), IVOIRE, TRAIT) for q, d in ((B2, u), (C2, w))])), run_time=0.5)
        self.wait(2.0)
        self.next_section(r"\resultat[Donc]{$ABC$ est rectangle et isocèle en $A$}{}")
        self.add_sound("accord 3")
        self.wait(2.2)

        # Quatre points sur un cercle : deux d'entre eux voient le même segment sous le même angle.
        K, R = p(0, 0.1) * k, 2.6 * k
        Q = polaire(R, -28 * D, K)
        S = polaire(R, 208 * D, K)
        P = polaire(R, 138 * D, K)
        m = ValueTracker(95 * D)

        def vue(X, tex, d):
            g, h = np.arctan2((Q - X)[1], (Q - X)[0]), np.arctan2((S - X)[1], (S - X)[0])
            g, h = (g if g < 0 else g - TAU), (h if h < 0 else h - TAU)
            return VGroup(segment(X, Q, GRIS, CONSTRUIT), segment(X, S, GRIS, CONSTRUIT), angle(X, 0.62 * k, g, h, OR, TRAIT, 0.3), lettre(tex, IVOIRE, X, d))
        mobile = always_redraw(lambda: vue(polaire(R, m.get_value(), K), "C", 0.36 * polaire(1, m.get_value())))
        self.next_section("$C$ parcourt l’arc : il voit toujours $[BD]$ sous le même angle que $A$.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.play(FadeIn(Circle(radius=R, color=GRIS, stroke_width=CONSTRUIT).move_to(K)), FadeIn(segment(Q, S, CIEL, FORT)), FadeIn(VGroup(lettre("B", IVOIRE, Q, p(0.3, -0.16)), lettre("D", IVOIRE, S, p(-0.32, -0.14)))), run_time=0.6)
        self.add_sound("goutte 3")
        self.play(FadeIn(vue(P, "A", p(-0.26, 0.24))), run_time=0.5)
        self.add_sound("goutte 5")
        self.play(FadeIn(mobile), run_time=0.5)
        self.add_sound("glisse 5 3 2")
        self.play(m.animate.set_value(42 * D), run_time=2.0, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\propriete{Si $A$, $B$, $D$ ne sont pas alignés, les quatre points sont \textbf{cocycliques} quand ce nombre est réel : $\dfrac{z_D-z_A}{z_B-z_A}\times\dfrac{z_B-z_C}{z_D-z_C}$.}")
        self.add_sound("accord 4")
        self.wait(1.4)
        self.play(m.animate.set_value(70 * D), run_time=1.8, rate_func=DOUX)
        self.wait(3.2)
