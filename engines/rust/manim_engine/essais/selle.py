from manim import *

class Espace(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=70 * DEGREES, theta=-50 * DEGREES, zoom=0.8)
        ax = ThreeDAxes(x_range=[-3, 3], y_range=[-3, 3], z_range=[-2, 2], x_length=6, y_length=6, z_length=4)
        f = lambda x, y: 0.5 * (x ** 2 - y ** 2) / 2
        s = Surface(lambda u, v: ax.c2p(u, v, f(u, v)), u_range=[-2, 2], v_range=[-2, 2], resolution=(24, 24), fill_opacity=0.8, checkerboard_colors=[BLUE_D, BLUE_E], stroke_width=0.5)
        s.set_fill_by_value(axes=ax, colorscale=[(BLUE, -1), (GREEN, 0), (YELLOW, 0.5), (RED, 1)], axis=2)
        lab = ax.get_axis_labels(MathTex("x"), MathTex("y"), MathTex("z"))
        titre = MathTex(r"z=\frac{x^2-y^2}{4}").to_corner(UL)
        self.add_fixed_in_frame_mobjects(titre)
        self.play(Create(ax), Write(titre), FadeIn(lab))
        self.play(Create(s), run_time=2)
        t = ValueTracker(0)
        p = always_redraw(lambda: Dot3D(ax.c2p(1.6 * np.cos(t.get_value()), 1.6 * np.sin(t.get_value()), f(1.6 * np.cos(t.get_value()), 1.6 * np.sin(t.get_value()))), color=YELLOW, radius=0.1))
        c = ParametricFunction(lambda a: ax.c2p(1.6 * np.cos(a), 1.6 * np.sin(a), f(1.6 * np.cos(a), 1.6 * np.sin(a))), t_range=[0, TAU], color=YELLOW, stroke_width=4)
        self.play(Create(c))
        self.add(p)
        self.begin_ambient_camera_rotation(rate=0.3)
        self.play(t.animate.set_value(TAU), run_time=4, rate_func=linear)
        self.stop_ambient_camera_rotation()
        n = Arrow3D(ax.c2p(0, 0, 0), ax.c2p(0, 0, 1.8), color=RED, resolution=8)
        self.play(Create(n))
        self.move_camera(phi=0, theta=-90 * DEGREES, run_time=1.5)
        self.wait(0.5)
