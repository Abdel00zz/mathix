#! description {Le triangle du début revient sur sa feuille quadrillée. Le calcul donne le nombre i : l'angle droit et les deux côtés égaux se marquent.}
class Triangle(Scene):
    def construct(self):
        k = TOUT
        O = p(-2, -2) * k

        def ici(x, y):
            return O + k * p(x, y)
        A, B, C = ici(1, 1), ici(4, 2), ici(0, 4)
        u, v = unite(B - A), unite(C - A)
        doute = VGroup(angle_droit(A, u, v, MAUVE, 0.34), nom("?", MAUVE, A + 0.66 * (u + v), 44))

        self.next_section("Revenons au triangle du début. Nous avons maintenant l’outil.")
        self.play(FadeIn(feuille(O, -1, 5, -1, 5, k)), run_time=0.6)
        self.add_sound("goutte 3")
        self.play(FadeIn(plein([A, B, C], CIEL, 0.16).couche("aire")), FadeIn(VGroup(segment(B, C, GRIS, CONSTRUIT), segment(A, B, CIEL, FORT), segment(A, C, VIOLET, FORT))), FadeIn(doute),
                  *[FadeIn(VGroup(point(q, IVOIRE), nom(t, IVOIRE, q + d))) for q, t, d in ((A, "A", p(-0.1, -0.34)), (B, "B", p(0.33, 0.04)), (C, "C", p(0.3, 0.24)))], run_time=0.9)
        self.wait(2.4)

        self.next_section(r"\application{On donne $A(1+i)$, $B(4+2i)$ et $C(4i)$. Quelle est la nature du triangle $ABC$ ?}")
        self.add_sound("goutte 4")
        self.wait(4.0)
        self.next_section(r"\ligne[On a]{\dfrac{z_C-z_A}{z_B-z_A}=\dfrac{-1+3i}{3+i}}{On calcule les deux différences.}")
        self.add_sound("goutte 3")
        self.wait(3.0)
        self.next_section(r"\ligne{=\dfrac{i\,(3+i)}{3+i}=i}{Le numérateur est $i$ fois le dénominateur.}")
        self.add_sound("goutte 5")
        self.wait(3.0)
        self.next_section(r"\ligne[Or]{$\arg(i)\equiv\dfrac{\pi}{2}\ [2\pi]$, et l’angle en $A$ est droit}{}")
        self.add_sound("cloche 5")
        self.play(FadeOut(doute), FadeIn(angle_droit(A, u, v, OR, 0.34)), run_time=0.6)
        self.wait(2.2)
        self.next_section(r"\ligne[et]{$|i|=1$, alors $AC=AB$}{Le module du quotient compare les longueurs.}")
        self.add_sound("goutte 5")
        self.play(FadeIn(VGroup(*[segment(0.5 * (A + q) - 0.13 * normale(w), 0.5 * (A + q) + 0.13 * normale(w), IVOIRE, TRAIT) for q, w in ((B, u), (C, v))])), run_time=0.5)
        self.wait(2.2)
        self.next_section(r"\resultat[Donc]{$ABC$ est rectangle et isocèle en $A$}{}")
        self.add_sound("accord 3")
        self.wait(2.8)

        self.next_section("Nos yeux le pensaient. Le calcul le prouve.")
        self.add_sound("accord 5")
        self.wait(3.0)
