#! description {Sur une droite graduée, un bond de 9 en avant puis deux bonds de 4 en arrière mènent à 1. Les bonds prennent les noms a, u, b et v. Puis trois barres contenant n au carré et 2 sont comparées à trois n au carré et 5 : il reste 1.}
class Bezout(Scene):
    def construct(self):
        u, x0 = 0.56, -2.9
        P = lambda n, y=0.0: p(x0 + n * u, y)
        self.next_section("Avec des bonds de $9$ et de $4$, peut-on avancer d’exactement $1$ ?")
        droite = axe(0, 11, x0, u, 0, 1, (0, 1, 5, 9))
        modeles = VGroup(saut(P(0, 2.55), P(9, 2.55), CIEL, 0.28), nom("9", CIEL, P(4.5, 2.35)), saut(P(0, -2.3), P(4, -2.3), OR, 0.24), nom("4", OR, P(2, -2.5)))
        self.add_sound("souffle 2")
        self.play(FadeIn(droite), FadeIn(modeles), run_time=0.9)
        quoi = mystere(OR, P(1, 0.62), 52)
        self.play(FadeIn(quoi), run_time=0.4)
        self.wait(2.3)

        self.next_section(r"Un bond de $9$ en avant, deux bonds de $4$ en arrière : $9\times1+4\times(-2)=1$.")
        self.play(FadeOut(quoi), FadeOut(modeles), FadeIn(point(P(0), IVOIRE, 0.1)), run_time=0.4)
        b9, r1, r2 = saut(P(0), P(9), CIEL, 1.15, FORT), saut(P(9), P(5), OR, -0.62, FORT), saut(P(5), P(1), OR, -0.62, FORT, marge=0.19)
        n9, n4, n5 = nom("+9", CIEL, P(4.5, 1.55), 40), nom("-4", OR, P(7, -1.1), 40), nom("-4", OR, P(3, -1.1), 40)
        self.add_sound("glisse 1 6 0.9")
        self.play(Create(b9), FadeIn(n9), run_time=1.0, rate_func=DOUX)
        self.add_sound("glisse 5 3 0.7")
        self.play(Create(r1), FadeIn(n4), run_time=0.8, rate_func=DOUX)
        self.add_sound("glisse 3 1 0.7")
        self.play(Create(r2), FadeIn(n5), run_time=0.8, rate_func=DOUX)
        self.add_sound("cloche 8")
        self.play(FadeIn(point(P(1), CORAIL, 0.15)), run_time=0.3)
        self.wait(1.9)

        self.next_section(r"\propriete{Si $d=a\wedge b$, alors il existe des entiers $u$ et $v$ tels que $au+bv=d$.}")
        # Les mêmes bonds, avec les lettres de la propriété.
        bu, bv, bd = nom("au", CIEL, P(4.5, 1.55), 44), nom("bv", OR, P(5, -1.1), 44), nom("d", CORAIL, P(1, -0.85), 44)
        self.add_sound("accord 4")
        self.play(ReplacementTransform(n9, bu), ReplacementTransform(VGroup(n4, n5), bv), FadeIn(bd), run_time=0.8, rate_func=LENT)
        self.wait(3.6)

        self.next_section(r"\propriete{\textbf{Théorème de Bézout} : $a\wedge b=1$ si, et seulement si, l’équation $au+bv=1$ a des solutions entières.}")
        self.add_sound("cloche 8")
        self.play(ReplacementTransform(bd, nom("d=1", CORAIL, P(0.75, -0.95), 44)), run_time=0.6)
        self.wait(4.0)

        self.next_section(r"\application{Montrer que $n^2+2$ et $3n^2+5$ sont premiers entre eux, pour tout entier $n$.}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.4)
        c, l = 0.4, 1.35
        def paquet(x, y, unites, k):
            V = VGroup(RoundedRectangle(width=l, height=0.74, corner_radius=0.08, color=k, stroke_width=CONSTRUIT, fill_color=k, fill_opacity=0.24).move_to(p(x + l / 2, y)), signe("n^2", p(x + l / 2, y), 38, IVOIRE))
            return V.add(*[RoundedRectangle(width=c - 0.06, height=0.74, corner_radius=0.08, color=k, stroke_width=CONSTRUIT, fill_color=k, fill_opacity=0.5).move_to(p(x + l + (i + 0.5) * c, y)) for i in range(unites)])
        pas = l + 2 * c + 0.2
        haut = VGroup(*[paquet(-3.5 + k * pas, 0.85, 2, CIEL) for k in range(3)])
        bas = VGroup(*[paquet(-3.5 + k * pas, -0.85, 2 if k < 2 else 1, OR) for k in range(3)])
        self.add_sound("corde 3")
        self.play(FadeIn(haut[0]), FadeIn(bas), run_time=0.7)
        self.wait(1.3)
        self.next_section(r"\ligne[On a]{3(n^2+2)-(3n^2+5)=1}{Trois fois le premier, moins le second : il reste un.}")
        self.add_sound("goutte 4")
        self.play(FadeIn(haut[1], shift=0.3 * LEFT), FadeIn(haut[2], shift=0.3 * LEFT), run_time=0.6)
        self.add_sound("goutte 6")
        seule = haut[2][3]
        self.play(bas.animate.shift(1.7 * UP).set_opacity(0.0), *[h.animate.set_opacity(0.16) for h in (haut[0], haut[1], *haut[2][:3])], run_time=1.0, rate_func=LENT)
        self.play(FadeIn(nom("1", CORAIL, seule.get_center() + p(0, 0.72), 40)), seule.animate.set_color(CORAIL), run_time=0.4)
        self.wait(1.5)
        self.next_section(r"\resultat[Donc]{(n^2+2)\wedge(3n^2+5)=1}{C’est le théorème de Bézout.}")
        self.add_sound("accord 4")
        self.wait(2.8)

        self.next_section(r"\attention{$3\times5+7\times(-1)=8$, et pourtant $3\wedge7=1$. \textbf{Seule} la valeur $1$ permet de conclure.}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.4)
        faux, bon = tuile(r"3\wedge7=8", CORAIL, p(0, 0.85), 3.3, 1.15, 60), tuile(r"3\wedge7=1", OR, p(0, -0.85), 3.3, 1.15, 60, 0.3)
        self.play(FadeIn(faux), run_time=0.4)
        self.add_sound("grave")
        self.play(Create(barre(p(-1.5, 0.4), p(1.5, 1.3))), run_time=0.5)
        self.play(FadeIn(bon), run_time=0.4)
        self.wait(2.8)
