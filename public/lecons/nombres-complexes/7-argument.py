#! description {Plusieurs points sont à la même distance du centre : seule leur direction change. Un arc mesure cette direction. Puis un point se place grâce aux signes du cosinus et du sinus.}
#! point M dans -3:3 -3:3 pas 1
class Argument(Scene):
    def construct(self):
        k = 1.0  # l’élève tire un point sur ce dessin : même échelle sur tous les écrans
        O, R = ORIGIN, 2.5 * k
        plan = feuille(O, -3, 3, -3, 3, k)
        a = ValueTracker(40 * D)

        def ici():
            return polaire(R, a.get_value(), O)
        cercle = Circle(radius=R, color=GRIS, stroke_width=CONSTRUIT)
        bras = always_redraw(lambda: VGroup(fleche(O, ici(), CIEL, FORT), point(ici())))

        self.next_section("Tous ces points ont le même module. Pour choisir $M$, il manque une direction.")
        self.play(FadeIn(plan), FadeIn(cercle), run_time=0.6)
        autres = VGroup(*[point(polaire(R, t * D, O), IVOIRE, 0.08) for t in (100, 165, 220, 285, 335)])
        for j, q in enumerate(autres):
            self.add_sound(f"goutte {j + 1}")
            self.play(FadeIn(q), run_time=0.2)
        self.add_sound("cloche 5")
        self.play(FadeIn(bras), FadeIn(nom("M", CORAIL, polaire(R + 0.36, 40 * D, O))), run_time=0.5)
        self.wait(2.0)

        self.next_section(r"\definition{Un \textbf{argument} de $z\neq 0$ est une mesure de l’angle $(\vec e_1\,;\overrightarrow{OM})$, à $2\pi$ près.}")
        reste = [x for x in self.mobjects if x not in (plan, cercle, bras)]
        ang = always_redraw(lambda: VGroup(angle(O, 0.9 * k, 0, a.get_value()), nom(r"\theta", OR, polaire(1.2 * k, 0.5 * a.get_value(), O))))
        e1 = VGroup(fleche(O, p(k, 0), IVOIRE, TRAIT, 0.22), nom(r"\vec e_1", IVOIRE, p(0.7 * k, -0.32), PETIT))
        self.add_sound("accord 4")
        self.play(FadeOut(autres), FadeIn(e1), FadeIn(ang), run_time=0.7)
        self.wait(3.8)

        self.next_section("Le triangle rectangle relie tout : $x=r\\cos\\theta$ et $y=r\\sin\\theta$.")

        def triangle():
            q = ici()
            X = p(q[0], 0)
            return VGroup(segment(O, X, VIOLET, FORT), segment(X, q, ROSE, FORT), nom("x", VIOLET, p(0.5 * q[0], -0.3)), nom("y", ROSE, p(q[0] + 0.28, 0.5 * q[1])), nom("r", CIEL, polaire(0.62 * R, a.get_value(), O) + 0.3 * normale(polaire(1, a.get_value()))))
        tri = always_redraw(triangle)
        self.add_sound("goutte 4")
        self.play(FadeOut(e1), FadeIn(tri), *[FadeOut(x) for x in reste if x is not autres], run_time=0.6)
        self.bring_to_front(bras)
        self.add_sound("glisse 3 6 1.6")
        self.play(a.animate.set_value(62 * D), run_time=1.6, rate_func=DOUX)
        self.play(a.animate.set_value(36 * D), run_time=1.5, rate_func=DOUX)
        self.wait(0.9)

        self.next_section(r"\propriete{Avec $r=|z|$, on obtient la \textbf{forme trigonométrique} : $z=r(\cos\theta+i\sin\theta)$.}")
        self.add_sound("accord 4")
        self.wait(4.4)

        # Un exemple où le signe du cosinus décide.
        W, t = 1.35 * k, 2 * PI / 3
        E = p(0.5, -1.2) * k
        C = polaire(2 * W, t, E)
        X, Y = p(C[0], E[1]), p(E[0], C[1])
        self.next_section(r"\application{Écrire $z=-1+i\sqrt3$ sous forme trigonométrique.}")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.4)
        self.add_sound("goutte 4")
        self.play(FadeIn(feuille(E, -2, 1.5, -0.5, 2.5, W, 0.5)), FadeIn(VGroup(tirets(C, X), tirets(C, Y), graduation(E, X - E, "-1"), graduation(E, Y - E, r"\sqrt3", sous=False, cote=1))), FadeIn(VGroup(fleche(E, C, CIEL, FORT), lettre("z", CORAIL, C, p(-0.24, 0.28)))), run_time=0.7)
        self.wait(1.8)
        self.next_section(r"\ligne[On a]{r=\sqrt{1+3}=2}{On commence par le module.}")
        self.add_sound("goutte 3")
        self.play(FadeIn(nom("2", CIEL, 0.5 * (E + C) + p(-0.28, -0.16))), run_time=0.4)
        self.wait(1.6)
        self.next_section(r"\ligne[Alors]{\cos\theta=-\dfrac12\ \text{ et }\ \sin\theta=\dfrac{\sqrt3}{2}}{On divise chaque partie par le module.}")
        self.add_sound("goutte 4")
        self.play(FadeIn(segment(E, X, VIOLET, FORT)), FadeIn(segment(E, Y, ROSE, FORT)), run_time=0.5)
        self.wait(2.4)
        self.next_section(r"\ligne[Donc]{$\theta=\dfrac{2\pi}{3}$ : à gauche et en haut}{Le cosinus est négatif, le sinus est positif.}")
        b = ValueTracker(0.02)
        self.add(always_redraw(lambda: angle(E, 0.75 * k, 0, b.get_value())))
        self.add_sound("glisse 2 6 1")
        self.play(b.animate.set_value(t), run_time=1.1, rate_func=DOUX)
        self.play(FadeIn(nom(r"\dfrac{2\pi}{3}", OR, polaire(1.14 * k, 42 * D, E), 26)), run_time=0.3)
        self.wait(1.3)
        self.next_section(r"\resultat{z=2\left(\cos\dfrac{2\pi}{3}+i\sin\dfrac{2\pi}{3}\right)}{}")
        self.add_sound("accord 3")
        self.wait(2.6)

        # Pour la question : un point à placer.
        self.next_section("Une distance, une direction : le point est trouvé. À vous d’en placer un.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.3)
        M = Dot(p(1, 1) * k, radius=0.14, color=CORAIL).set_z_index(6)
        self.play(FadeIn(plan), FadeIn(graduation(ORIGIN, p(k, 0), "1")), FadeIn(always_redraw(lambda: fleche(ORIGIN, M.get_center(), CIEL, FORT))), FadeIn(M), run_time=0.3)
        self.wait(1.6)
