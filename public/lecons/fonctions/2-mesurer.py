#! description {Trois voyageurs mesurent le même trajet : l'oiseau, le taxi et le roi des échecs. Chaque façon de mesurer a sa boule : un cercle, un losange, un carré.}
class Mesurer(ThreeDScene):
    def construct(self):
        z = 0.62 if HAUT else 1.0
        u = 0.78
        O = p(-1.3, -2.0)
        self.set_camera_orientation(phi=0, theta=-90 * D, zoom=z, focal_distance=30)

        def q(x, y):
            return O + u * p(x, y)
        rues = VGroup(*[Line(q(x, -0.4), q(x, 5.0), color=IVOIRE, stroke_width=2, stroke_opacity=0.22) for x in range(-1, 5)],
                      *[Line(q(-1.4, y), q(4.4, y), color=IVOIRE, stroke_width=2, stroke_opacity=0.22) for y in range(0, 5)])
        bouts = VGroup(Dot(q(0, 0), radius=0.11, color=IVOIRE), Dot(q(3, 4), radius=0.11, color=IVOIRE))

        self.next_section("Trois pas vers l’est, quatre vers le nord. Quelle est la distance ?")
        self.add_sound("cloche 2")
        self.play(FadeIn(rues), FadeIn(bouts), run_time=0.8)
        self.wait(2.2)

        self.next_section("L’oiseau vole tout droit : $5$. Le taxi suit les rues : $7$.")
        oiseau = Line(q(0, 0), q(3, 4), color=OR, stroke_width=8)
        taxi = fil([q(0, 0), q(3, 0), q(3, 4)], CIEL, 8)
        self.add_sound("glisse 3 6 1")
        self.play(Create(oiseau), run_time=1.1)
        self.add_sound("glisse 2 5 1.6")
        self.play(Create(taxi), run_time=1.8)
        self.wait(0.6)

        self.next_section("Le roi des échecs avance aussi en diagonale : $4$ coups.")
        R = [q(0, 0), q(1, 1), q(2, 2), q(3, 3), q(3, 4)]
        for i in range(4):
            self.add_sound("goutte 4")
            self.play(Create(Line(R[i], R[i + 1], color=CORAIL, stroke_width=8)), FadeIn(Dot(R[i + 1], radius=0.1, color=CORAIL)), run_time=0.5)
        self.wait(1.2)

        # La boule : tous les points à distance 1, selon la façon de mesurer.
        self.next_section(r"\definition{Une \textbf{norme} est une façon de mesurer. Sa \textbf{boule} réunit les points à distance $1$ au plus.}")
        self.play(*[FadeOut(m) for m in self.mobjects], run_time=0.5)
        k = ValueTracker(0.0)

        def puissance():
            # De 1 (losange) à 2 (cercle), puis vers l'infini (carré).
            s = k.get_value()
            return 1 + s if s <= 1 else 2 / max(0.06, 2 - s)

        def rayon(c, s, w=0.0):
            m = puissance()
            return (abs(c) ** m + abs(s) ** m + abs(w) ** m) ** (-1 / m)
        r0 = 1.75

        def boule():
            P = [r0 * rayon(np.cos(t), np.sin(t)) * p(np.cos(t), np.sin(t)) for t in np.linspace(0, TAU, 193)]
            return VMobject(stroke_color=OR, stroke_width=7, fill_color=OR, fill_opacity=0.16).set_points_as_corners(P)
        croix = VGroup(Line(p(-2.3, 0), p(2.3, 0), color=IVOIRE, stroke_width=2), Line(p(0, -2.3), p(0, 2.3), color=IVOIRE, stroke_width=2)).set_opacity(0.4)
        B = always_redraw(boule)
        self.add_sound("corde 2")
        self.play(FadeIn(croix), FadeIn(B), run_time=0.8)
        self.wait(2.8)

        self.next_section("Pour le taxi, un losange. Pour l’oiseau, un cercle. Pour le roi, un carré.")
        self.wait(1.4)
        self.add_sound("cloche 4")
        self.play(k.animate.set_value(1.0), run_time=1.5, rate_func=DOUX)
        self.wait(0.7)
        self.add_sound("cloche 6")
        self.play(k.animate.set_value(2.0), run_time=1.7, rate_func=DOUX)
        self.wait(0.8)

        self.next_section("Dans l’espace : un octaèdre, une sphère, puis un cube.")
        self.play(FadeOut(B), FadeOut(croix), run_time=0.4)
        k.set_value(0.0)

        def solide():
            m = puissance()

            def face(axe, sens):
                # Une face du cube, gonflée vers l'extérieur : les arêtes restent nettes.
                def f(a, b):
                    c = [np.tan(a), np.tan(b)]
                    v = np.array(c[:axe] + [1.0] + c[axe:])
                    return sens * r0 * v * (abs(v[0]) ** m + abs(v[1]) ** m + abs(v[2]) ** m) ** (-1 / m)
                return nappe(f, [-PI / 4, PI / 4], [-PI / 4, PI / 4], OR, 1.0, (24, 24))
            return VGroup(*[face(axe, sens) for axe in range(3) for sens in (1, -1)])
        S = always_redraw(solide)
        self.move_camera(phi=66 * D, theta=-64 * D, run_time=0.05)
        self.add_sound("glisse 2 7 5")
        self.play(FadeIn(S), run_time=0.7)
        self.move_camera(theta=-40 * D, added_anims=[k.animate.set_value(1.0)], run_time=2.2, rate_func=DOUX)
        self.move_camera(theta=-20 * D, added_anims=[k.animate.set_value(1.93)], run_time=2.4, rate_func=DOUX)
        self.wait(1.4)
