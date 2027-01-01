from manim import *
import numpy as np
class Lorenz(ThreeDScene):
    def construct(self):
        axes = ThreeDAxes(x_range=(-50, 50, 10), y_range=(-50, 50, 10), z_range=(0, 50, 10), x_length=8, y_length=8, z_length=5)
        self.set_camera_orientation(phi=70 * DEGREES, theta=-45 * DEGREES)
        self.add(axes)
        def f(s, sigma=10, rho=28, beta=8 / 3):
            x, y, z = s
            return np.array([sigma * (y - x), x * (rho - z) - y, x * y - beta * z])
        def rk4(s0, dt, n):
            pts = [np.array(s0, dtype=float)]
            for _ in range(n):
                s = pts[-1]
                k1 = f(s); k2 = f(s + dt / 2 * k1); k3 = f(s + dt / 2 * k2); k4 = f(s + dt * k3)
                pts.append(s + dt / 6 * (k1 + 2 * k2 + 2 * k3 + k4))
            return np.array(pts)
        couleurs = color_gradient([BLUE, RED], 3)
        courbes = VGroup()
        for k, c in enumerate(couleurs):
            p = rk4([1, 1, 20 + k * 0.1], 0.01, 1200)
            print(p.shape, np.round(p[-1], 2))
            courbe = VMobject().set_points_smoothly([axes.c2p(*q) for q in p[::4]]).set_stroke(c, 2)
            courbes.add(courbe)
        self.begin_ambient_camera_rotation(rate=0.1)
        self.play(*[Create(c, rate_func=linear) for c in courbes], run_time=5)
        self.wait()
