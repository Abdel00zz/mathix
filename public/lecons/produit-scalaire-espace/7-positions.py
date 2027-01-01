#! description {Une droite plantée perpendiculairement à un plan est dirigée par son vecteur normal. Puis deux plans : leurs vecteurs normaux sont parallèles, ou perpendiculaires, comme les plans eux-mêmes.}
class Positions(Scene):
    def construct(self):
        k = TOUT
        N = unite(NORMAL)
        S = Espace(p(-0.7, -0.9) * k, 1.0 * k, 10, 20, CONTACT)
        t = ValueTracker(0.0)
        cache = derriere_plan(S, CONTACT, TRAVERS, PENTE, 2.5, 2.3)
        nappe = plan3(S, CONTACT, TRAVERS, PENTE, 2.5, 2.3)
        droite = VGroup(droite3(S, CONTACT - 1.5 * N, CONTACT, CORAIL, TRAIT, cache), droite3(S, CONTACT, CONTACT + 4.1 * N, CORAIL, TRAIT), nom("(D)", CORAIL, S.ici(CONTACT + 3.9 * N) + p(0.48, 0)))
        normal = VGroup(fleche3(S, CONTACT + 1.3 * PENTE, CONTACT + 1.3 * PENTE + 0.5 * NORMAL, OR), nom(r"\vec n", OR, S.ici(CONTACT + 1.3 * PENTE + 0.5 * NORMAL) + p(0.3, 0.1)))
        self.next_section("Une droite est orthogonale à un plan quand un vecteur normal à ce plan la dirige.")
        self.add_sound("corde 2")
        self.play(FadeIn(nappe), FadeIn(normal), run_time=0.7)
        self.wait(0.8)
        self.add_sound("cloche 4")
        self.play(FadeIn(droite), FadeIn(droit3(S, CONTACT, N, -1 * PENTE, OR, 0.32, TRAIT)), run_time=0.6)
        self.wait(2.4)

        A = CONTACT + 1.5 * N
        self.next_section(r"\propriete{La droite qui passe par $A$, orthogonale au plan $ax+by+cz+d=0$, a pour \textbf{représentation paramétrique} : $\begin{cases}x=x_A+at\\y=y_A+bt\\z=z_A+ct\end{cases}$}")
        self.add_sound("goutte 4")
        self.play(FadeIn(lettre3(S, "A", IVOIRE, A, p(-0.34, 0.0))), run_time=0.4)
        mobile = always_redraw(lambda: VGroup(fleche3(S, A, A + t.get_value() * N, OR, FORT), lettre3(S, "M", CORAIL, A + t.get_value() * N, p(0.26, -0.28))))
        self.add(mobile)
        self.add_sound("glisse 3 6 2")
        self.play(t.animate.set_value(1.9), run_time=1.8, rate_func=DOUX)
        self.play(t.animate.set_value(0.9), run_time=1.3, rate_func=DOUX)
        self.wait(2.0)

        # Deux plans et leurs vecteurs normaux.
        T = Espace(p(-0.1, -0.75) * k, 1.05 * k, 24, 24)
        b = ValueTracker(0.0)
        u, K, K2 = p(0, 1, 0), p(0, -0.9, 0), p(0, 1.35, 1.5)

        def second():
            s = b.get_value()
            v, m = p(np.cos(s), 0, np.sin(s)), p(-np.sin(s), 0, np.cos(s))
            c = (1 - s / (PI / 2)) * p(0, 0, 1.6) + s / (PI / 2) * p(0, 0, 0.1)
            g = VGroup(plan3(T, c, v, u, 1.7, 2.4, VIOLET, 0.2))
            q = c + 1.2 * u
            g.add(fleche3(T, q, q + 1.25 * m, VIOLET), nom(r"\vec n\,'", VIOLET, T.ici(q + 1.25 * m) + p(0.08, 0.34)))
            return g
        base = VGroup(plan3(T, ORIGIN, p(1, 0, 0), u, 1.9, 2.4, CIEL, 0.2), fleche3(T, -1.5 * u, -1.5 * u + 1.25 * p(0, 0, 1), CIEL), nom(r"\vec n", CIEL, T.ici(-1.5 * u + 1.25 * p(0, 0, 1)) + p(0, 0.34)))
        autre = always_redraw(second)
        self.next_section("Deux plans sont parallèles quand leurs vecteurs normaux sont colinéaires.")
        effacer(self)
        self.add_sound("accord 2")
        self.play(FadeIn(base), FadeIn(autre), run_time=0.7)
        self.wait(3.0)
        self.next_section("Ils sont perpendiculaires quand leurs vecteurs normaux sont orthogonaux : $\\vec n\\cdot\\vec n\\,'=0$.")
        self.add_sound("glisse 2 6 2")
        self.play(b.animate.set_value(PI / 2), run_time=2.4, rate_func=DOUX)
        self.add_sound("cloche 5")
        self.wait(2.8)

        # La droite de la bille.
        R = Espace(p(0, 0.2) * k, 0.66 * k, -28, 20, CENTRE)
        cb = derriere_plan(R, CONTACT, TRAVERS, PENTE, 3.6, 3.4)
        self.next_section(r"\application{Le centre de la bille est $\Omega(2\,;3\,;4)$. Trouver la droite $(D)$ passant par $\Omega$, orthogonale à $(P):x+2y+2z-7=0$.}")
        effacer(self)
        self.add_sound("goutte 3")
        self.play(FadeIn(bille(R)), FadeIn(point3(R, CENTRE, IVOIRE, 0.08)), FadeIn(nom(r"\Omega", IVOIRE, R.ici(CENTRE) + p(0.3, -0.14))), run_time=0.7)
        self.wait(3.2)
        self.next_section(r"\ligne[On a]{$\vec n(1\,;2\,;2)$ dirige $(D)$}{C’est le vecteur normal au plan.}")
        self.add_sound("goutte 4")
        self.play(FadeIn(VGroup(droite3(R, CENTRE - 5 * N, CENTRE - 3 * N, OR, TRAIT, cb), droite3(R, CENTRE - 3 * N, CENTRE + 4.3 * N, OR, TRAIT), nom("(D)", OR, R.ici(CENTRE + 4.3 * N) + p(0.5, 0)))), run_time=0.6)
        self.wait(2.0)
        self.next_section(r"\resultat[Donc]{$(D):\ \begin{cases}x=2+t\\y=3+2t\\z=4+2t\end{cases}\quad(t\in\mathbb R)$}{}")
        self.add_sound("accord 3")
        self.wait(3.0)
