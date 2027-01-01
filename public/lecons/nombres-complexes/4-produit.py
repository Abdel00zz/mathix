#! description {Un rectangle partagé en quatre morceaux montre les quatre termes d'un produit ; celui qui porte i au carré change de signe. Puis une flèche, multipliée par i, fait un quart de tour.}
class Produit(Scene):
    def construct(self):
        k = TOUT
        # Un rectangle de côtés 2+i et 1+3i : quatre morceaux, quatre termes.
        u = 1.3 * k
        x, y = -1.95 * k, -2.55 * k
        L, l, H, h = 2 * u, u, u, 2.9 * u
        bords = VGroup(nom("2", IVOIRE, p(x + L / 2, y + H + h + 0.32)), nom("i", IVOIRE, p(x + L + l / 2, y + H + h + 0.32)), nom("1", IVOIRE, p(x - 0.34, y + h + H / 2)), nom("3i", IVOIRE, p(x - 0.4, y + h / 2)))
        vide = VGroup(*[case(*c, GRIS, 0.0) for c in ((x, y + h, L, H), (x + L, y + h, l, H), (x, y, L, h), (x + L, y, l, h))])
        M = [case(x, y + h, L, H, VIOLET), case(x, y, L, h, ROSE), case(x + L, y + h, l, H, ROSE), case(x + L, y, l, h, CORAIL)]
        T = [nom("2", VIOLET, M[0].get_center()), nom("6i", ROSE, M[1].get_center()), nom("i", ROSE, M[2].get_center()), nom("3i^2", CORAIL, M[3].get_center())]

        self.next_section("Un produit se développe comme l’aire d’un rectangle : ici, les côtés sont $2+i$ et $1+3i$.")
        self.add_sound("souffle 2")
        self.play(FadeIn(vide), run_time=0.7)
        self.play(FadeIn(bords), run_time=0.5)
        self.wait(2.8)

        self.next_section(r"\application{Calculer $(2+i)(1+3i)$.}")
        self.add_sound("goutte 3")
        self.wait(2.4)
        self.next_section(r"\ligne[On a]{(2+i)(1+3i)=2+6i+i+3i^2}{Quatre morceaux, donc quatre produits.}")
        for j in range(4):
            self.add_sound(f"goutte {j + 2}")
            self.play(FadeIn(M[j]), FadeIn(T[j]), run_time=0.45)
        self.wait(1.4)
        self.next_section(r"\ligne[Or]{3i^2=-3}{Ce morceau devient un nombre réel, et il change de signe.}")
        neuf = nom("-3", VIOLET, M[3].get_center())
        self.add_sound("grave")
        self.play(FadeOut(T[3]), FadeIn(neuf), M[3].animate.set_color(VIOLET), run_time=0.8)
        self.wait(1.6)
        self.next_section(r"\resultat[Donc]{(2+i)(1+3i)=-1+7i}{}")
        self.add_sound("accord 3")
        self.play(Indicate(VGroup(M[0], M[3]), scale_factor=1.0, color=IVOIRE), run_time=0.8)
        self.play(Indicate(VGroup(M[1], M[2]), scale_factor=1.0, color=IVOIRE), run_time=0.8)
        self.wait(1.0)

        # Multiplier par i : ce que le calcul donne, la figure le montre.
        U, O = 1.0 * k, p(0, -1.1) * k

        def ici(a, b):
            return O + U * p(a, b)
        plan = feuille(O, -3, 3, -1, 4, U)
        r, d = np.sqrt(10) * U, np.arctan2(1, 3)
        t = ValueTracker(0.0)
        z = VGroup(fleche(O, ici(3, 1), CIEL, FORT), point(ici(3, 1), CIEL), nom("3+i", CIEL, ici(3, 1) + p(0.3, 0.4)))
        self.next_section("Développons aussi $i(3+i)=3i+i^2$. On trouve $-1+3i$ : c’est un quart de tour.")
        self.play(*[FadeOut(q) for q in self.mobjects], run_time=0.4)
        self.play(FadeIn(plan), FadeIn(graduation(O, p(U, 0), "1")), FadeIn(graduation(O, p(0, U), "i", sous=False, cote=1)), run_time=0.5)
        self.add_sound("corde 3")
        self.play(FadeIn(z), run_time=0.5)
        self.wait(0.9)
        tourne = always_redraw(lambda: VGroup(fleche(O, polaire(r, d + t.get_value(), O), CORAIL, FORT), point(polaire(r, d + t.get_value(), O)), arc(O, 0.78 * k, d, d + t.get_value())))
        self.add(tourne)
        self.add_sound("glisse 2 6 1.8")
        self.play(t.animate.set_value(PI / 2), run_time=1.8, rate_func=DOUX)
        self.play(FadeIn(nom("-1+3i", CORAIL, ici(-1, 3) + p(-0.5, 0.4))), run_time=0.3)
        self.wait(1.5)

        self.next_section(r"\propriete{Multiplier par $i$, c’est faire un \textbf{quart de tour} autour de $O$, dans le sens direct.}")
        self.add_sound("accord 4")
        self.play(FadeIn(angle_droit(O, unite(p(3, 1)), unite(p(-1, 3)), OR, 0.3)), run_time=0.5)
        self.wait(3.6)

        # Les puissances de i : quatre quarts de tour.
        R = 2.1 * k
        places = [(R, 0), (0, R), (-R, 0), (0, -R)]
        noms = [("1", p(0.34, -0.34)), ("i", p(0.3, 0.3)), ("i^2=-1", p(-0.98, 0.34)), ("i^3=-i", p(0.98, -0.3))]
        self.next_section("Partons de $1$. Après quatre quarts de tour, on retrouve $1$ : donc $i^4=1$.")
        self.play(*[FadeOut(q) for q in self.mobjects], run_time=0.4)
        axes = VGroup(segment(p(-R - 0.9, 0), p(R + 0.9, 0), GRIS, GUIDE), segment(p(0, -R - 0.6), p(0, R + 0.6), GRIS, GUIDE), Circle(radius=R, color=GRIS, stroke_width=GUIDE))
        w = ValueTracker(0.0)
        bras = always_redraw(lambda: VGroup(fleche(ORIGIN, polaire(R, w.get_value()), CIEL, FORT)))
        self.play(FadeIn(axes), FadeIn(bras), FadeIn(lettre("1", IVOIRE, p(R, 0), noms[0][1])), run_time=0.5)
        for j in range(1, 5):
            self.add_sound(f"glisse {j} {j + 1} 0.8")
            self.play(w.animate.set_value(j * PI / 2), FadeIn(arc(ORIGIN, R, (j - 1) * PI / 2 + 0.06, j * PI / 2 - 0.06, OR, FORT, 0.26)), run_time=0.8, rate_func=DOUX)
            if j < 4:
                self.play(FadeIn(lettre(noms[j][0], IVOIRE, p(*places[j]), noms[j][1])), run_time=0.25)
        self.add_sound("accord 4")
        self.wait(1.2)

        self.next_section(r"\propriete{Les puissances de $i$ reviennent \textbf{tous les quatre rangs} : $i^{4k+r}=i^r$.}")
        self.play(w.animate.set_value(4 * PI), run_time=2.4, rate_func=DOUX)
        self.wait(2.0)
