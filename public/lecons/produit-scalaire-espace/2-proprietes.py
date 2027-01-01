#! description {Deux vecteurs mis bout à bout ont des projections qui se suivent. Quand l'angle devient droit, la projection disparaît. Puis un tétraèdre régulier tourne jusqu'à montrer deux arêtes opposées en croix.}
class Proprietes(Scene):
    def construct(self):
        k = TOUT
        S = Espace(p(-2.8, -1.1) * k, 1.2 * k, 62, 22)
        u, v, w = p(0, 1, 0), p(1.1, 1.5, 1.7), p(-1.5, 1.7, 0.5)
        P, Q = v, v + w
        K, L = p(0, P[1], 0), p(0, Q[1], 0)

        def figure():
            g = VGroup(droite3(S, p(0, -0.5, 0), p(0, 4.9, 0), GRIS, 2.4))
            g.add(tirets3(S, P, K), tirets3(S, Q, L), droit3(S, K, u, P - K, GRIS, 0.24), droit3(S, L, -1 * u, Q - L, GRIS, 0.24))
            g.add(droite3(S, ORIGIN, K, VIOLET, 9), droite3(S, K, L, ROSE, 9))
            g.add(fleche3(S, ORIGIN, P, VIOLET), fleche3(S, P, Q, ROSE), fleche3(S, ORIGIN, Q, CORAIL))
            g.add(nom(r"\vec v", VIOLET, S.ici(0.55 * P) + p(-0.28, 0.24)), nom(r"\vec w", ROSE, S.ici(0.5 * (P + Q)) + p(0.06, 0.36)), nom(r"\vec v+\vec w", CORAIL, S.ici(0.62 * Q) + p(0.5, -0.26), PETIT))
            g.add(fleche3(S, 3.7 * u, 4.7 * u, CIEL), nom(r"\vec u", CIEL, S.ici(4.2 * u) + p(0, 0.4)))
            return g
        vue = always_redraw(figure)
        self.next_section("Mettons $\\vec v$ et $\\vec w$ bout à bout. Leurs projections sur $\\vec u$ se mettent aussi bout à bout.")
        self.add_sound("corde 3")
        self.play(FadeIn(vue), run_time=0.8)
        self.wait(0.8)
        self.add_sound("glisse 2 5 2")
        self.play(S.az.animate.set_value(18), run_time=2.6, rate_func=DOUX)
        self.wait(1.8)

        self.next_section(r"\propriete{Le produit scalaire est \textbf{bilinéaire}. On le développe comme d’habitude : $\vec u\cdot(\vec v+\vec w)=\vec u\cdot\vec v+\vec u\cdot\vec w$.}")
        self.add_sound("accord 4")
        self.wait(3.8)
        self.next_section(r"\propriete{Il est aussi \textbf{symétrique} : $\vec u\cdot\vec v=\vec v\cdot\vec u$. Et un nombre se met devant : $(k\vec u)\cdot\vec v=k\,(\vec u\cdot\vec v)$.}")
        self.add_sound("accord 3")
        self.wait(3.6)

        # La projection s'annule quand l'angle devient droit.
        T = Espace(p(-0.9, -1.5) * k, 1.3 * k, 24, 20)
        a = ValueTracker(38 * D)
        e1, e2 = p(0, 1, 0), unite(p(0.35, 0, 1))

        def orth():
            t = a.get_value()
            q = 2.7 * (np.cos(t) * e1 + np.sin(t) * e2)
            m = 2.7 * np.cos(t) * e1
            g = VGroup(plan3(T, 0.9 * e1 + 1.25 * e2, e1, e2, 2.1, 1.7, GRIS, 0.1), droite3(T, -1.1 * e1, 2.9 * e1, GRIS, 2.4))
            if np.cos(t) > 0.03:
                g.add(tirets3(T, q, m), droite3(T, ORIGIN, m, VIOLET, 9))
            g.add(fleche3(T, ORIGIN, 1.5 * e1, CIEL), fleche3(T, ORIGIN, q, VIOLET))
            g.add(nom(r"\vec u", CIEL, T.ici(1.15 * e1) + p(0, -0.4)), nom(r"\vec v", VIOLET, T.ici(0.75 * q) + p(-0.34, 0.14)))
            if np.cos(t) < 0.001:
                g.add(droit3(T, ORIGIN, e1, e2, OR, 0.34, TRAIT))
            return g
        self.next_section(r"\propriete{Dire que $\vec u$ et $\vec v$ sont \textbf{orthogonaux}, c’est dire que : $\vec u\cdot\vec v=0$.}")
        effacer(self)
        self.add_sound("corde 2")
        self.play(FadeIn(always_redraw(orth)), run_time=0.5)
        self.add_sound("glisse 5 2 1.8")
        self.play(a.animate.set_value(PI / 2), run_time=2.0, rate_func=DOUX)
        self.add_sound("cloche 6")
        self.wait(2.4)

        # Un tétraèdre régulier : deux arêtes opposées.
        R = Espace(p(0, 0), 1.75 * k, 27, 13)
        A, B, C, Dd = p(1, 1, 1), p(1, -1, -1), p(-1, 1, -1), p(-1, -1, 1)
        aretes = [(A, C, B, Dd), (A, Dd, B, C), (B, C, A, Dd), (B, Dd, A, C)]

        def tetra():
            o = R.oeil()
            g = VGroup()
            for x, y, f, h in aretes:
                if np.dot(f, o) > 0 and np.dot(h, o) > 0:
                    g.add(tirets3(R, x, y))
                else:
                    g.add(droite3(R, x, y, GRIS, CONSTRUIT))
            g.add(tirets3(R, C, Dd, VIOLET, TRAIT) if np.dot(A, o) > 0 and np.dot(B, o) > 0 else droite3(R, C, Dd, VIOLET, FORT))
            g.add(droite3(R, A, B, CIEL, FORT))
            for t, q in (("A", A), ("B", B), ("C", C), ("D", Dd)):
                s = R.ici(q)
                g.add(point(s, IVOIRE, 0.08), nom(t, IVOIRE, s + 0.36 * unite(s), PETIT))
            return g
        self.next_section(r"\application{$ABCD$ est un tétraèdre régulier d’arête $a$. Montrer que $(AB)$ et $(CD)$ sont orthogonales.}")
        effacer(self)
        self.add_sound("goutte 3")
        self.play(FadeIn(always_redraw(tetra)), run_time=0.7)
        self.wait(2.9)
        self.next_section(r"\ligne[On a]{\overrightarrow{AB}\cdot\overrightarrow{CD}=\overrightarrow{AB}\cdot(\overrightarrow{AD}-\overrightarrow{AC})}{On fait partir tous les vecteurs de A.}")
        self.add_sound("goutte 3")
        self.wait(3.0)
        self.next_section(r"\ligne{=\overrightarrow{AB}\cdot\overrightarrow{AD}-\overrightarrow{AB}\cdot\overrightarrow{AC}}{On développe.}")
        self.add_sound("goutte 4")
        self.wait(2.6)
        self.next_section(r"\ligne[Or]{$\overrightarrow{AB}\cdot\overrightarrow{AD}=\overrightarrow{AB}\cdot\overrightarrow{AC}=\dfrac{a^2}{2}$}{Chaque face est un triangle équilatéral.}")
        self.add_sound("goutte 5")
        self.wait(3.0)
        self.next_section(r"\resultat[Donc]{$\overrightarrow{AB}\cdot\overrightarrow{CD}=0$ : $(AB)$ et $(CD)$ sont orthogonales}{}")
        self.add_sound("glisse 2 6 2")
        self.play(R.az.animate.set_value(0), R.el.animate.set_value(0), run_time=2.2, rate_func=DOUX)
        self.add_sound("accord 3")
        self.wait(1.4)

        self.next_section(r"\attention{Ces deux droites ne se coupent \textbf{jamais}. Elles sont orthogonales, mais non perpendiculaires.}")
        self.add_sound("glisse 6 3 2")
        self.play(R.az.animate.set_value(27), R.el.animate.set_value(13), run_time=2.4, rate_func=DOUX)
        self.wait(2.6)
