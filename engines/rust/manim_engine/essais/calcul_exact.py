from manim import *
import sympy as sp
from scipy.integrate import solve_ivp

# Une fonction, sa dérivée et son minimum : tout est calculé, rien n'est recopié à la main.
class Etude(Scene):
    def construct(self):
        x = sp.symbols("x")
        f = x**3 / 3 - x
        df = sp.diff(f, x)
        zeros = sp.solve(df, x)
        titre = MathTex("f(x) = " + sp.latex(f), "\\qquad f'(x) = " + sp.latex(df)).to_edge(UP)
        axes = Axes(x_range=[-3, 3, 1], y_range=[-2, 2, 1], x_length=9, y_length=5).shift(DOWN * 0.5)
        courbe = axes.plot(sp.lambdify(x, f), x_range=[-2.4, 2.4], color=BLUE)
        self.play(Write(titre), Create(axes))
        self.play(Create(courbe))
        points = VGroup(*[Dot(axes.c2p(a, f.subs(x, a)), color=RED) for a in zeros])
        valeurs = VGroup(*[MathTex(sp.latex(f.subs(x, a))).scale(0.8).next_to(p, UP if a < 0 else DOWN) for a, p in zip(zeros, points)])
        self.play(FadeIn(points), Write(valeurs))
        self.wait()


# Un pendule lâché de très haut : la vraie équation, sans l'approximation des petites oscillations.
class Pendule(Scene):
    def construct(self):
        depart = 170 * DEGREES
        sol = solve_ivp(lambda t, y: [y[1], -9.81 * np.sin(y[0])], (0, 10), [depart, 0], dense_output=True)
        temps = ValueTracker(0)
        centre = UP
        bout = lambda: centre + 2.5 * np.array([np.sin(sol.sol(temps.get_value())[0]), -np.cos(sol.sol(temps.get_value())[0]), 0])
        tige = always_redraw(lambda: Line(centre, bout(), color=GREY))
        boule = always_redraw(lambda: Dot(bout(), radius=0.18, color=BLUE))
        self.add(tige, boule, Dot(centre, radius=0.05))
        self.play(temps.animate.set_value(10), run_time=10, rate_func=linear)
