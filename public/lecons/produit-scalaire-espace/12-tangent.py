#! description {Une droite s'éloigne d'une sphère : deux points communs, puis un seul, puis aucun. Retour à la bille : la droite perpendiculaire au plan, passant par le centre, la perce au point de contact.}
class Tangent(Scene):
    def construct(self):
        k = TOUT
        N = unite(NORMAL)
        R = 2.0
        S = Espace(p(0, -0.45) * k, 1.28 * k, 24, 18)
        h = ValueTracker(0.8)
        cb = derriere_boule(S, ORIGIN, R)
        I, J, Z = p(1, 0, 0), p(0, 1, 0), p(0, 0, 1)
        g = unite(p(0.35, 1, 0.12))
        m = unite(vect(g, p(1, 0, 0.2)))
        m = m if m[2] > 0 else -1 * m
        fond = VGroup(boule(S, ORIGIN, R, CORAIL), cercle3(S, ORIGIN, I, J, R, CORAIL, CONSTRUIT, cb, 0.4))

        def perce():
            d = h.get_value()
            c = d * m
            a = VGroup()
            if d < R - 0.02:
                r = np.sqrt(R * R - d * d)
                a.add(droite3(S, c - 3.1 * g, c - r * g, OR, TRAIT, cb), tirets3(S, c - r * g, c + r * g, OR), droite3(S, c + r * g, c + 3.1 * g, OR, TRAIT, cb), point3(S, c - r * g), point3(S, c + r * g))
            else:
                a.add(droite3(S, c - 3.1 * g, c + 3.1 * g, OR, TRAIT, cb))
                if d < R + 0.02:
                    a.add(point3(S, c))
            return a
        vue = always_redraw(perce)
        self.next_section("Une droite peut couper une sphère en deux points, la toucher en un seul, ou passer à côté.")
        self.add_sound("corde 2")
        self.play(FadeIn(fond), FadeIn(vue), run_time=0.7)
        self.wait(1.3)
        self.add_sound("glisse 3 5 1.8")
        self.play(h.animate.set_value(2.0), run_time=1.9, rate_func=DOUX)
        self.add_sound("cloche 5")
        self.wait(1.1)
        self.add_sound("glisse 5 6 0.8")
        self.play(h.animate.set_value(2.35), run_time=0.9, rate_func=DOUX)
        self.wait(1.2)

        # Le plan tangent.
        A = CONTACT
        T = Espace(p(0.2, 0.3) * k, 0.68 * k, -24, 18, CENTRE)
        t = ValueTracker(1.9)

        def dans():
            s = t.get_value()
            q = A + 3.0 * (np.cos(s) * TRAVERS - np.sin(s) * PENTE)
            return VGroup(fleche3(T, A, q, VIOLET, FORT), droit3(T, A, N, q - A, OR, 0.42, TRAIT), lettre3(T, "M", CORAIL, q, 0.36 * unite(T.ici(q) - T.ici(A))))
        rayon = VGroup(droite3(T, CENTRE, A, OR, FORT), point3(T, CENTRE, IVOIRE), nom(r"\Omega", IVOIRE, T.ici(CENTRE) + p(0.32, 0.1)), lettre3(T, "A", IVOIRE, A, p(-0.3, -0.2)))
        self.next_section(r"\propriete{Le \textbf{plan tangent} à la sphère en $A$ est l’ensemble des points $M$ tels que : $\overrightarrow{\Omega A}\cdot\overrightarrow{AM}=0$.}")
        effacer(self)
        self.add_sound("accord 2")
        self.play(FadeIn(bille(T)), FadeIn(rayon), run_time=0.7)
        tourne = always_redraw(dans)
        self.play(FadeIn(tourne), run_time=0.4)
        self.add_sound("glisse 2 5 2.4")
        self.play(t.animate.set_value(-1.2), run_time=2.6, rate_func=DOUX)
        self.wait(2.2)

        # L'énigme, enfin résolue.
        Q = Espace(p(0.1, 0.35) * k, 0.68 * k, -28, 20, CENTRE)
        cp = derriere_plan(Q, CONTACT, TRAVERS, PENTE, 3.6, 3.4)
        haut = CENTRE + 3 * N
        axe = VGroup(droite3(Q, CENTRE - 5 * N, CONTACT, OR, TRAIT, cp), tirets3(Q, CONTACT, haut, OR), droite3(Q, haut, CENTRE + 4.3 * N, OR, TRAIT), nom("(D)", OR, Q.ici(CENTRE + 4.3 * N) + p(0.5, 0)), point3(Q, CENTRE, IVOIRE, 0.08), nom(r"\Omega", IVOIRE, Q.ici(CENTRE) + p(0.3, -0.16)))
        self.next_section(r"\application{La bille touche le plan $(P):x+2y+2z-7=0$ en un point $H$. Trouver $H$.}")
        effacer(self)
        self.add_sound("goutte 3")
        self.play(FadeIn(bille(Q)), FadeIn(axe), run_time=0.7)
        self.wait(2.4)
        self.next_section(r"\ligne[On a]{$H$ est sur $(D)$, donc $H(2+t\,;3+2t\,;4+2t)$}{La droite passe par le centre, et elle est orthogonale au plan.}")
        self.add_sound("goutte 3")
        self.wait(3.4)
        self.next_section(r"\ligne[Or]{$H$ est sur la sphère, donc $t^2+4t^2+4t^2=9$}{On remplace dans l’équation de la bille.}")
        self.add_sound("goutte 4")
        self.wait(3.2)
        self.next_section(r"\ligne[Donc]{$t=1$ ou $t=-1$}{La droite perce la sphère en deux points.}")
        self.add_sound("goutte 5")
        deux = VGroup(point3(Q, haut, IVOIRE, 0.1), point3(Q, CONTACT, IVOIRE, 0.1))
        self.play(FadeIn(deux), run_time=0.5)
        self.wait(2.4)
        self.next_section(r"\ligne[Or]{pour $t=-1$, on a $1+2\times1+2\times2-7=0$}{Ce point est dans le plan. L’autre n’y est pas.}")
        self.add_sound("goutte 5")
        self.play(FadeIn(VGroup(point3(Q, CONTACT), nom("H", CORAIL, Q.ici(CONTACT) + p(-0.34, -0.14)))), run_time=0.5)
        self.wait(2.8)
        self.next_section(r"\resultat[Donc]{H(1\,;1\,;2)}{}")
        self.add_sound("accord 3")
        self.wait(2.4)

        L = Espace(p(0.1, 0.35) * k, 0.68 * k, -28, 20, CENTRE)
        bas = CENTRE - RAYON * Z
        self.next_section("L’œil aurait répondu le point le plus bas. Il n’est même pas dans le plan.")
        vue2 = always_redraw(lambda: VGroup(bille(L), droite3(L, CENTRE, CONTACT, OR, FORT), droit3(L, CONTACT, N, -1 * PENTE, OR, 0.5), point3(L, CENTRE, IVOIRE, 0.08), point3(L, CONTACT), nom("H", CORAIL, L.ici(CONTACT) + p(-0.34, -0.14)), point3(L, bas, MAUVE)))
        effacer(self, 0.3)
        self.play(FadeIn(vue2), run_time=0.4)
        self.add_sound("glisse 3 6 2")
        self.play(L.az.animate.set_value(-40.4), L.el.animate.set_value(15), run_time=2.0, rate_func=DOUX)
        self.add_sound("accord 5")
        self.wait(2.8)
