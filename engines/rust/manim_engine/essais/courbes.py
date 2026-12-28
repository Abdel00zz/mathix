from manim import *


class Courbes(Scene):
    def construct(self):
        axes = Axes(x_range=[-10, 10.3, 1], y_range=[-1.5, 1.5, 1], x_length=10, axis_config={"color": GREEN}, x_axis_config={"numbers_to_include": np.arange(-10, 10.01, 2), "numbers_with_elongated_ticks": np.arange(-10, 10.01, 2)}, tips=False)
        noms = axes.get_axis_labels()
        sinus = axes.plot(lambda x: np.sin(x), color=BLUE)
        cosinus = axes.plot(lambda x: np.cos(x), color=RED)
        nom_s = axes.get_graph_label(sinus, r"\sin(x)", x_val=-10, direction=UP / 2)
        nom_c = axes.get_graph_label(cosinus, label=r"\cos(x)")
        vert = axes.get_vertical_line(axes.i2gp(TAU, cosinus), color=YELLOW, line_func=Line)
        nom_v = axes.get_graph_label(cosinus, r"x=2\pi", x_val=TAU, direction=UR, color=WHITE)
        tout = VGroup(axes, sinus, cosinus, vert)
        etiquettes = VGroup(noms, nom_s, nom_c, nom_v)
        self.play(Create(tout), FadeIn(etiquettes), run_time=2)
        self.play(FadeOut(tout, etiquettes))

        ax = Axes(x_range=[0, 5], y_range=[0, 6], x_axis_config={"numbers_to_include": [2, 3]}, tips=False)
        l = ax.get_axis_labels(MathTex("x"), MathTex("f(x)"))
        c1 = ax.plot(lambda x: 4 * x - x**2, x_range=[0, 4], color=BLUE_C)
        c2 = ax.plot(lambda x: 0.8 * x**2 - 3 * x + 4, x_range=[0, 4], color=GREEN_B)
        d1, d2 = ax.get_vertical_line(ax.input_to_graph_point(2, c1), color=YELLOW), ax.get_vertical_line(ax.i2gp(3, c1), color=YELLOW)
        riemann = ax.get_riemann_rectangles(c1, x_range=[0.3, 0.6], dx=0.03, color=BLUE, fill_opacity=0.5)
        aire = ax.get_area(c2, [2, 3], bounded_graph=c1, color=GREY, opacity=0.5)
        self.add(ax, l)
        self.play(LaggedStart(Create(c1), Create(c2), lag_ratio=0.5))
        self.play(FadeIn(d1, d2, riemann, aire))
        self.play(FadeOut(*self.mobjects))

        ax = Axes(x_range=[0, 10], y_range=[0, 100, 10], axis_config={"include_tip": False})
        t = ValueTracker(0)
        f = lambda x: 2 * (x - 5) ** 2
        g = ax.plot(f, color=MAROON)
        p = Dot(point=[ax.coords_to_point(t.get_value(), f(t.get_value()))])
        p.add_updater(lambda x: x.move_to(ax.c2p(t.get_value(), f(t.get_value()))))
        xs = np.linspace(*ax.x_range[:2], 200)
        mini = xs[f(xs).argmin()]
        self.add(ax, g, p)
        self.play(t.animate.set_value(mini))

        ax2 = Axes(x_range=[0, 40, 5], y_range=[-8, 32, 5], x_length=9, y_length=6, x_axis_config={"numbers_to_include": np.arange(0, 40, 5)}, y_axis_config={"numbers_to_include": np.arange(-5, 34, 5)}, tips=False)
        chaleur = ax2.plot_line_graph(x_values=[0, 8, 38, 39], y_values=[20, 0, 0, -5])
        lab = ax2.get_axis_labels(x_label=Tex(r"$\Delta Q$"), y_label=Tex(r"T[$^\circ C$]"))
        self.clear()
        self.play(Create(ax2), FadeIn(lab, chaleur))
        self.wait(0.3)
