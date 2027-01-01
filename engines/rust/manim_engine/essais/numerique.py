from manim import *
from scipy.integrate import solve_ivp, quad
from scipy.interpolate import CubicSpline
from scipy.optimize import brentq, minimize_scalar
import sympy as sp


class Numerique(ThreeDScene):
    def construct(self):
        x = sp.symbols("x")
        f = sp.exp(-x) * sp.sin(3 * x)
        fp = sp.diff(f, x)
        g, gp = sp.lambdify(x, f, "numpy"), sp.lambdify(x, fp, "numpy")
        self.add_fixed_in_frame_mobjects(e := MathTex("f(x)=" + sp.latex(f), r"\quad f'(x)=" + sp.latex(sp.simplify(fp)), font_size=30).to_edge(UP))
        ax = Axes(x_range=[0, 4], y_range=[-0.4, 0.8, 0.2], x_length=8, y_length=4)
        c = ax.plot(g, color=BLUE)
        self.play(Create(ax), Create(c))
        r = brentq(gp, 0.1, 1)
        m = minimize_scalar(lambda t: g(t), bounds=(1, 2), method="bounded").x
        aire, _ = quad(g, 0, PI / 3)
        self.play(*[FadeIn(Dot(ax.c2p(t, g(t)), color=RED)) for t in (r, m)], Write(MathTex(rf"\int \approx {aire:.4f}", font_size=30).to_edge(DOWN)))
        self.play(*[FadeOut(o) for o in self.mobjects])
        sigma, rho, beta = 10, 28, 8 / 3
        sol = solve_ivp(lambda t, u: [sigma * (u[1] - u[0]), u[0] * (rho - u[2]) - u[1], u[0] * u[1] - beta * u[2]], (0, 25), [1, 1, 1], t_eval=np.linspace(0, 25, 2500), rtol=1e-6)
        pts = 0.11 * (sol.y.T - np.array([0, 0, 25]))
        cs = CubicSpline(np.linspace(0, 1, 6), [0, 1, 0, -1, 0, 1])
        self.set_camera_orientation(phi=75 * DEGREES, theta=-60 * DEGREES)
        l = VMobject(stroke_width=1.5).set_points_as_corners(pts).set_color_by_gradient(BLUE, TEAL, YELLOW, RED)
        self.begin_ambient_camera_rotation(0.2)
        self.play(Create(l), run_time=5, rate_func=linear)
        self.wait()
