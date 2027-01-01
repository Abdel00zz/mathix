from manim import *


def rk4(f, y, h):
    k1 = f(y); k2 = f(y + h / 2 * k1); k3 = f(y + h / 2 * k2); k4 = f(y + h * k3)
    return y + h / 6 * (k1 + 2 * k2 + 2 * k3 + k4)


class PenduleDouble(Scene):
    G, L1, L2, M1, M2 = 9.81, 1.5, 1.4, 1.0, 1.0

    def derive(self, y):
        a, b, u, v = y
        d = a - b
        den = 2 * self.M1 + self.M2 - self.M2 * np.cos(2 * d)
        du = (-self.G * (2 * self.M1 + self.M2) * np.sin(a) - self.M2 * self.G * np.sin(a - 2 * b) - 2 * np.sin(d) * self.M2 * (v**2 * self.L2 + u**2 * self.L1 * np.cos(d))) / (self.L1 * den)
        dv = 2 * np.sin(d) * (u**2 * self.L1 * (self.M1 + self.M2) + self.G * (self.M1 + self.M2) * np.cos(a) + v**2 * self.L2 * self.M2 * np.cos(d)) / (self.L2 * den)
        return np.array([u, v, du, dv])

    def construct(self):
        pivot = 1.5 * UP
        etats = [np.array([PI / 2 + e, PI, 0.0, 0.0]) for e in (0, 0.02, 0.04)]
        couleurs = color_gradient([BLUE, TEAL, YELLOW], 3)

        def points(y):
            p = pivot + self.L1 * np.array([np.sin(y[0]), -np.cos(y[0]), 0])
            return p, p + self.L2 * np.array([np.sin(y[1]), -np.cos(y[1]), 0])

        def fabrique(k):
            p, q = points(etats[k])
            g = VGroup(Line(pivot, p, stroke_width=3), Line(p, q, stroke_width=3), Dot(p, 0.08), Dot(q, 0.11, color=couleurs[k]))

            def avance(m, dt):
                n = max(1, int(round(dt / 0.004)))
                for _ in range(n):
                    etats[k] = rk4(self.derive, etats[k], dt / n)
                p, q = points(etats[k])
                m[0].put_start_and_end_on(pivot, p)
                m[1].put_start_and_end_on(p, q)
                m[2].move_to(p)
                m[3].move_to(q)
            g.add_updater(avance)
            return g

        pendules = VGroup(*map(fabrique, range(3)))
        traces = VGroup(*[TracedPath(p[3].get_center, stroke_color=c, stroke_width=3, dissipating_time=0.8, stroke_opacity=[0, 1]) for p, c in zip(pendules, couleurs)])
        self.add(traces, pendules, Dot(pivot, 0.05))
        self.wait(6)
        pendules.suspend_updating()
        self.wait(0.5)
