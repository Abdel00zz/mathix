#! description {Un point tourne sur un cercle, et l'on voit ses deux coordonnées. La caméra change de place : le trajet est une hélice. De côté, elle dessine une sinusoïde. De dessus, elle dessine le cosinus.}
class Onde(ThreeDScene):
    def construct(self):
        r, x0, v = 1.75 * TOUT, -4.6 * TOUT, 9.2 * TOUT / (4 * PI)
        t = ValueTracker(0.0)

        def axe(a):
            return p(x0 + v * a, 0, 0)

        def M(a):
            return p(x0 + v * a, r * np.cos(a), r * np.sin(a))

        def trace():
            a = max(t.get_value(), 0.02)
            n = max(int(a * 14), 2)
            return fil([M(a * i / n) for i in range(n + 1)], IVOIRE, 6)

        def aiguille():
            a = t.get_value()
            c, m = p(x0 + v * a, r * np.cos(a), 0), M(a)
            return VGroup(fil([axe(a) + r * p(0, np.cos(s), np.sin(s)) for s in [TAU * i / 72 for i in range(73)]], CIEL, 5, 0.75),
                          Line(axe(a), m, color=IVOIRE, stroke_width=4), Line(axe(a), c, color=CIEL, stroke_width=9), Line(c, m, color=CORAIL, stroke_width=9), Dot3D(m, radius=0.12, color=OR))
        self.set_camera_orientation(phi=90 * D, theta=0, zoom=1.55, focal_distance=400, frame_center=ORIGIN)
        croix = VGroup(Line(p(x0, -2.1 * TOUT, 0), p(x0, 2.1 * TOUT, 0), color=IVOIRE, stroke_width=2), Line(p(x0, 0, -2.1 * TOUT), p(x0, 0, 2.1 * TOUT), color=IVOIRE, stroke_width=2)).set_opacity(0.4)
        self.next_section("Un point tourne sur un cercle de rayon $1$.")
        self.add(croix)
        self.play(FadeIn(always_redraw(trace)), FadeIn(always_redraw(aiguille)), run_time=0.6)
        self.add_sound("glisse 2 5 3")
        self.play(t.animate.set_value(TAU / 8), run_time=2.6, rate_func=DOUX)
        self.wait(0.6)

        self.next_section(r"\definition{Le \textbf{cosinus} se lit à l’horizontale, le \textbf{sinus} à la verticale.}")
        self.add_sound("cloche 3")
        self.play(t.animate.set_value(TAU * 0.38), run_time=2.2, rate_func=DOUX)
        self.wait(2.4)

        self.next_section("Le point tourne et avance à la fois. Changeons de place pour voir son vrai trajet.")
        self.play(t.animate.set_value(TAU), run_time=1.6, rate_func=linear)
        self.add_sound("glisse 2 6 4")
        self.move_camera(phi=68 * D, theta=-48 * D, zoom=1.0, added_anims=[t.animate.set_value(2 * TAU)], run_time=3.8, rate_func=DOUX)
        self.wait(0.6)

        def tiges(sinus):
            f = (lambda a: p(x0 + v * a, 0, r * np.sin(a))) if sinus else (lambda a: p(x0 + v * a, r * np.cos(a), 0))
            c = CORAIL if sinus else CIEL
            return VGroup(*[Line(axe(a), f(a), color=c, stroke_width=5) for a in [TAU * i / 24 for i in range(49)]], fil([f(TAU * i / 60) for i in range(121)], c, 7))
        ligne = Line(axe(-0.3), axe(4 * PI + 0.3), color=IVOIRE, stroke_width=3)
        self.next_section("Vue de côté, la hauteur du point dessine une sinusoïde.")
        s = tiges(True)
        self.move_camera(phi=90 * D, theta=-90 * D, run_time=1.8, rate_func=DOUX)
        self.add_sound("cloche 5")
        self.play(FadeIn(ligne), FadeIn(s, lag_ratio=0.05), run_time=1.4)
        self.wait(1.6)

        self.next_section("Vue de dessus, elle dessine le cosinus. C’est la même courbe, décalée d’un quart de tour.")
        c = tiges(False)
        self.play(FadeOut(s), run_time=0.4)
        self.move_camera(phi=0, theta=-90 * D, run_time=1.8, rate_func=DOUX)
        self.add_sound("cloche 4")
        self.play(FadeIn(c, lag_ratio=0.05), run_time=1.4)
        self.wait(2.2)

        self.next_section(r"\propriete{Après un tour, tout recommence : la \textbf{période} du sinus est $2\pi$.}")
        self.play(FadeOut(c), run_time=0.4)
        self.move_camera(phi=78 * D, theta=-76 * D, zoom=0.98, run_time=1.6, rate_func=DOUX)
        self.play(FadeIn(tiges(True)), run_time=0.5)
        un = fil([M(TAU * i / 60) for i in range(61)], OR, 9).set_glow(0.2, 0.4)
        self.add_sound("accord 4")
        self.play(Create(un), run_time=1.4)
        self.play(un.animate.shift(p(v * TAU, 0, 0)), run_time=1.4, rate_func=DOUX)
        self.wait(0.8)
