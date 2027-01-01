#! description {Une flèche va de 1 à moins 1 par un demi-tour. Coupé en deux, ce demi-tour passe par un point hors de la droite réelle : le nombre i.}
class Naissance(Scene):
    def construct(self):
        R = 2.9
        c = p(0, -1.5)
        angle = ValueTracker(0)

        def bord(t, r=R):
            return c + r * p(np.cos(t), np.sin(t))

        axe = Line(p(-BORD, c[1]), p(BORD, c[1]), color=GRIS, stroke_width=3)
        noms = VGroup(Dot(c, radius=0.06, color=PALE), etoile(bord(0), OR, 0.11), etoile(bord(PI), CORAIL, 0.11),
                      lettre("0", 50, PALE, 0.0, c[1] - 0.5), lettre("1", 58, OR, R, c[1] - 0.52), lettre("-1", 58, CORAIL, -R - 0.12, c[1] - 0.52))
        fleche = always_redraw(lambda: rayon(c, bord(angle.get_value()), CIEL, 9))
        self.add(axe, noms, fleche)

        # On montre d'abord ce que l'élève sait déjà.
        self.next_section("Multiplier $1$ par $-1$, c’est faire un demi-tour.")
        self.wait(0.6)
        tour = Arc(radius=R, arc_center=c, start_angle=0, angle=PI, color=IVOIRE, stroke_width=4)
        self.add_sound("glisse 1 6 2.4")
        self.play(Create(tour), angle.animate.set_value(PI), run_time=2.4, rate_func=DOUX)
        self.wait(1.2)

        # La question vient avant la réponse : deux arcs, deux points d'interrogation, et le temps de chercher.
        self.next_section("Quel geste, fait deux fois de suite, donnerait ce demi-tour ?")
        moitie1 = Arc(radius=R, arc_center=c, start_angle=0.06, angle=PI / 2 - 0.12, color=OR, stroke_width=8)
        moitie2 = Arc(radius=R, arc_center=c, start_angle=PI / 2 + 0.06, angle=PI / 2 - 0.12, color=OR, stroke_width=8)
        q1 = MathTex("?", font_size=84, color=OR).move_to(bord(PI / 4, R + 0.55))
        q2 = MathTex("?", font_size=84, color=OR).move_to(bord(3 * PI / 4, R + 0.55))
        self.play(FadeOut(tour), angle.animate.set_value(0), run_time=0.8, rate_func=DOUX)
        self.add_sound("cloche 3")
        self.play(Create(moitie1), FadeIn(q1), run_time=0.7)
        self.add_sound("cloche 6")
        self.play(Create(moitie2), FadeIn(q2), run_time=0.7)
        self.wait(2.4)

        self.next_section("Un quart de tour. La flèche quitte alors la droite des réels.")
        balai = always_redraw(lambda: Sector(radius=R, arc_center=c, start_angle=0, angle=max(0.01, angle.get_value()), color=CIEL, fill_opacity=0.13, stroke_width=0))
        self.add(balai)
        self.bring_to_back(balai)
        self.add_sound("glisse 1 4 1.9")
        self.play(FadeOut(q1), angle.animate.set_value(PI / 2), run_time=1.9, rate_func=DOUX)
        astre = etoile(bord(PI / 2), CIEL, 0.17)
        o = onde(bord(PI / 2), CIEL)
        self.add_sound("cloche 8")
        self.play(GrowFromCenter(astre), o.animate.scale(4.5).set_stroke(opacity=0), run_time=1.0)
        self.remove(o)
        self.wait(1.5)

        self.next_section("Appelons $i$ ce nouveau nombre, et refaisons le même geste.")
        nom = lettre("i", 132, CIEL, 0.0, c[1] + R + 0.78)
        self.add_sound("accord 4")
        self.play(FadeIn(nom, scale=0.3), run_time=0.8)
        self.wait(0.5)
        self.add_sound("glisse 4 6 1.7")
        self.play(FadeOut(q2), angle.animate.set_value(PI), run_time=1.7, rate_func=DOUX)
        choc = onde(bord(PI), CORAIL)
        self.add_sound("cloche 6")
        self.play(choc.animate.scale(4).set_stroke(opacity=0), run_time=0.9)
        self.remove(choc)
        self.wait(0.4)

        # Tout est vu : la définition arrive, et l'image ne garde que les deux nombres dont elle parle.
        self.next_section(r"\definition{Le nombre \textbf{$i$} n’est pas un réel. Son carré vaut $-1$ : \textbf{$i^2=-1$}.}")
        self.play(FadeOut(balai), moitie1.animate.set_stroke(opacity=0.35), moitie2.animate.set_stroke(opacity=0.35), noms[3].animate.set_opacity(0.3), noms[4].animate.set_opacity(0.3), run_time=0.8)
        self.play(Indicate(nom, color=IVOIRE, scale_factor=1.14), run_time=0.9)
        self.play(Indicate(noms[5], color=IVOIRE, scale_factor=1.25), run_time=0.9)
        self.wait(3.0)

        self.next_section("Et deux quarts de tour dans l’autre sens ?")
        self.play(angle.animate.set_value(0), FadeOut(moitie1), FadeOut(moitie2), FadeOut(nom), FadeOut(astre), noms[3].animate.set_opacity(0), noms[4].animate.set_opacity(1).shift(1.04 * UP), noms[5].animate.shift(1.04 * UP), run_time=0.8, rate_func=DOUX)
        tout = VGroup(axe, noms)
        c = p(0, 0.75)
        q3 = MathTex("?", font_size=84, color=MAUVE).move_to(bord(-PI / 2))
        self.play(tout.animate.shift(2.25 * UP), FadeIn(q3), run_time=0.7, rate_func=DOUX)
        self.wait(1.7)
        dessous = Arc(radius=R, arc_center=c, start_angle=-0.06, angle=-PI + 0.12, color=MAUVE, stroke_width=8)
        moins = VGroup(etoile(bord(-PI / 2), MAUVE, 0.17), lettre("-i", 92, MAUVE, 0.0, c[1] - R - 0.62))
        self.add_sound("glisse 6 1 2.4")
        self.play(FadeOut(q3), angle.animate.set_value(-PI), Create(dessous), Succession(Wait(1.0), FadeIn(moins, run_time=0.6)), run_time=2.4, rate_func=DOUX)

        self.next_section(r"\propriete{Le nombre $-i$ a le même carré : \textbf{$(-i)^2=-1$}.}")
        choc = onde(bord(-PI), CORAIL)
        self.add_sound("cloche 6")
        self.play(choc.animate.scale(4).set_stroke(opacity=0), dessous.animate.set_stroke(opacity=0.35), run_time=0.9)
        self.remove(choc)
        self.wait(2.8)

        self.next_section(r"\attention{On n’écrit pas $i=\sqrt{-1}$. Le symbole $\sqrt{x}$ demande un réel $x$ \textbf{positif}.}")
        faux = ecrit(r"i = \sqrt{-1}", 150, IVOIRE, p(0, 0))
        self.play(FadeOut(tout, dessous, moins, fleche), run_time=0.4)
        self.play(FadeIn(faux, scale=0.92), run_time=0.5)
        barre = Line(faux.get_corner(DL) + p(-0.4, -0.2), faux.get_corner(UR) + p(0.4, 0.2), color=CORAIL, stroke_width=9)
        self.add_sound("grave")
        self.play(Create(barre), faux.animate.set_opacity(0.45), run_time=0.6)
        self.wait(3.6)

        # L'image qui reste sous la question : le geste, et rien de ce qu'elle demande.
        c = p(0, -1.5)
        angle.set_value(PI / 2)
        fond = VGroup(Line(p(-BORD, c[1]), p(BORD, c[1]), color=GRIS, stroke_width=3), Arc(radius=R, arc_center=c, start_angle=0, angle=PI, color=OR, stroke_width=6).set_stroke(opacity=0.45),
                      etoile(bord(0), OR, 0.11), etoile(bord(PI), CORAIL, 0.11), etoile(bord(PI / 2), CIEL, 0.17), lettre("1", 64, OR, R, c[1] - 0.55), lettre("-1", 64, CORAIL, -R - 0.12, c[1] - 0.55), lettre("i", 132, CIEL, 0.0, c[1] + R + 0.78))
        self.play(FadeOut(faux, barre), FadeIn(fond, fleche), run_time=0.6)
