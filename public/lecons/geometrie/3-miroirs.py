#! description {L'empreinte d'un pied droit se retourne autour d'une droite, dans l'espace, et devient un pied gauche. Un second retournement redonne un pied droit, tourné d'un angle double. Avec deux axes parallèles, le pied a glissé.}
class Miroirs(ThreeDScene):
    def construct(self):
        k = TOUT
        O = p(0, -2.75 * k)

        def pied(droit=True, clair=1.0):
            """Une empreinte, orteils vers le haut. Le gros orteil est du côté intérieur."""
            s = 1 if droit else -1
            L = [(0.02, -0.78), (0.24, -0.62), (0.25, -0.3), (0.2, 0.0), (0.33, 0.28), (0.3, 0.5), (0.02, 0.6), (-0.27, 0.5), (-0.31, 0.24), (-0.16, -0.02), (-0.2, -0.36), (-0.2, -0.62)]
            c = OR if droit else CIEL
            g = VGroup(VMobject(fill_color=c, fill_opacity=clair, stroke_width=0).set_points_smoothly([p(s * x, y) for x, y in [*L, L[0]]]))
            for x, y, r in ((-0.25, 0.75, 0.125), (-0.03, 0.8, 0.09), (0.13, 0.75, 0.08), (0.26, 0.66, 0.07), (0.37, 0.55, 0.06)):
                g.add(Circle(radius=r, fill_color=c, fill_opacity=clair, stroke_width=0).move_to(p(s * x, y)))
            return g.scale(1.4 * k, about_point=ORIGIN)

        def pose(angle, droit=True, r=3.05, clair=1.0):
            """Le pied au bout d'un rayon issu de O, orteils vers l'extérieur."""
            return pied(droit, clair).rotate((angle - 90) * D, about_point=ORIGIN).shift(polaire(r * k, angle, O))

        def axe(angle):
            return DashedLine(polaire(-0.3 * k, angle, O), polaire(5.5 * k, angle, O), color=IVOIRE, stroke_width=5, dash_length=0.2)

        def tourne(g, neuf, d, q, sons):
            """Un demi-tour autour de la droite de direction d qui passe par q. La couleur change quand on voit la tranche."""
            self.add_sound(sons)
            self.play(Rotate(g, PI / 2, axis=d, about_point=q), run_time=0.9, rate_func=rate_functions.ease_in_sine)
            self.remove(g)
            neuf.rotate(-PI / 2, axis=d, about_point=q)
            self.add(neuf)
            self.play(Rotate(neuf, PI / 2, axis=d, about_point=q), run_time=0.9, rate_func=rate_functions.ease_out_sine)
            return neuf
        d1, d2 = polaire(1, 67.5), polaire(1, 112.5)
        self.set_camera_orientation(phi=0, theta=-90 * D, zoom=1.2, frame_center=p(1.15, -0.2) * k)
        self.next_section("Voici l’empreinte d’un pied droit. Retournons-la autour d’une droite, comme une page.")
        g = pose(45)
        self.play(FadeIn(g), run_time=0.6)
        self.play(Create(axe(67.5)), run_time=0.7)
        self.move_camera(phi=50 * D, theta=-108 * D, zoom=1.35, frame_center=p(0.95, 0, 0.3) * k, run_time=1.4, rate_func=DOUX)
        self.add(pose(45, True, 3.05, 0.28))
        g = tourne(g, pose(90, False), d1, O, "glisse 2 5 2")
        self.wait(0.5)

        self.next_section(r"\definition{La \textbf{symétrie axiale} garde les longueurs. Elle change un pied droit en pied gauche.}")
        self.move_camera(phi=0, theta=-90 * D, zoom=1.08, frame_center=p(0.95, 0) * k, run_time=1.4, rate_func=DOUX)
        self.wait(3.4)

        self.next_section("Un second axe coupe le premier. Retournons encore : le pied redevient droit.")
        self.play(Create(axe(112.5)), run_time=0.7)
        self.move_camera(phi=50 * D, theta=-72 * D, zoom=1.25, frame_center=p(0, 0, 0.3) * k, run_time=1.2, rate_func=DOUX)
        self.add(pose(90, False, 3.05, 0.28))
        g = tourne(g, pose(135), d2, O, "glisse 3 6 2")
        self.wait(0.4)

        self.next_section(r"\propriete{Deux symétries d’axes sécants donnent une \textbf{rotation}, d’un angle \textbf{double}.}")
        self.move_camera(phi=0, theta=-90 * D, zoom=1, frame_center=ORIGIN, run_time=1.4, rate_func=DOUX)
        self.add_sound("cloche 3")
        self.play(FadeIn(VGroup(secteur(O, 0.9 * k, 67.5, 112.5, CORAIL), lettre(r"45^\circ", 44, IVOIRE, O + p(0, 1.24 * k)))), run_time=0.5)
        f = pose(45, True, 3.05, 0.55)
        arc = fil([polaire(4.5 * k, 45 + 90 * i / 30, O) for i in range(31)], OR, 6)
        self.add_sound("glisse 2 6 2")
        self.play(Rotate(f, PI / 2, axis=OUT, about_point=O), Create(arc), run_time=1.6, rate_func=DOUX)
        self.play(FadeIn(lettre(r"90^\circ", 50, OR, O + p(0, 4.98 * k))), run_time=0.4)
        self.wait(1.6)

        self.next_section(r"\propriete{Avec deux axes \textbf{parallèles}, on obtient une \textbf{translation}.}")
        self.clear()
        e = 1.35 * k
        for x in (-e, e):
            self.add(DashedLine(p(x, -2.4 * k), p(x, 2.4 * k), color=IVOIRE, stroke_width=5, dash_length=0.2))

        def droit(x, s, c=1.0):
            return pied(s, c).scale(1.05, about_point=ORIGIN).shift(p(x, 0))
        g = droit(-2 * e, True)
        self.play(FadeIn(g), run_time=0.4)
        self.add(droit(-2 * e, True, 0.28))
        g = tourne(g, droit(0, False), UP, p(-e, 0), "glisse 2 4 2")
        self.add(droit(0, False, 0.28))
        g = tourne(g, droit(2 * e, True), UP, p(e, 0), "glisse 4 6 2")
        self.wait(0.7)

        self.next_section(r"\application{Le kaléidoscope : deux miroirs à $60^\circ$ montrent \textbf{six} images, trois droites et trois gauches.}")
        self.clear()
        r = VGroup(*[pied(i % 2 == 0).scale(0.85, about_point=ORIGIN).rotate((60 * i + (24 if i % 2 == 0 else 36) - 90) * D, about_point=ORIGIN).shift(polaire(1.95 * k, 60 * i + (24 if i % 2 == 0 else 36))) for i in range(6)])
        t = VGroup(*[fil([ORIGIN, polaire(3.1 * k, 60 * i)], IVOIRE, 3, 0.8 if i < 2 else 0.25) for i in range(6)])
        self.add_sound("accord 5")
        self.play(FadeIn(t), FadeIn(r, lag_ratio=0.3), run_time=1.6)
        self.play(Rotate(VGroup(r, t), 60 * D, axis=OUT, about_point=ORIGIN), run_time=2.8, rate_func=DOUX)
        self.wait(0.6)
