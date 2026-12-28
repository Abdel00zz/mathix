from manim import *


class Espace(ThreeDScene):
    def construct(self):
        axes = ThreeDAxes()
        self.set_camera_orientation(phi=75 * DEGREES, theta=-45 * DEGREES)
        texte = Text("Titre fixe").to_corner(UL)
        self.add_fixed_in_frame_mobjects(texte)
        self.add(axes)

        def gauss(u, v):
            d = np.sqrt(u * u + v * v)
            return np.array([u, v, np.exp(-(d**2 / (2 * 0.4**2)))])

        s = Surface(lambda u, v: axes.c2p(*gauss(u, v)), resolution=(20, 20), v_range=[-2, 2], u_range=[-2, 2])
        s.scale(2, about_point=ORIGIN)
        s.set_style(fill_opacity=1, stroke_color=GREEN)
        s.set_fill_by_checkerboard(ORANGE, BLUE, opacity=0.5)
        self.play(Create(s))
        self.begin_ambient_camera_rotation(rate=0.3)
        self.wait(1.2)
        self.stop_ambient_camera_rotation()
        self.play(FadeOut(s))
        solides = VGroup(Cube(1.2, fill_opacity=0.8), Cone(base_radius=0.8, height=1.5), Cylinder(radius=0.6, height=1.5), Torus(major_radius=0.8, minor_radius=0.25), Dodecahedron(edge_length=0.6)).arrange(RIGHT, buff=0.5)
        self.play(LaggedStart(*[FadeIn(x, scale=0.5) for x in solides], lag_ratio=0.2))
        self.play(Rotate(solides[0], PI / 2, axis=OUT), solides[3].animate.rotate(PI / 2, axis=RIGHT))
        helice = ParametricFunction(lambda t: np.array([np.cos(t), np.sin(t), 0.15 * t]), t_range=[-TAU, TAU, 0.05], color=RED)
        self.play(FadeOut(solides), Create(helice), Create(Arrow3D(ORIGIN, [2, 1, 1.5], color=BLUE)), run_time=1.5)
        self.move_camera(phi=30 * DEGREES, theta=-120 * DEGREES, zoom=1.3, run_time=1.5)
