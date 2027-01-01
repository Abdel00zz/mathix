from manim import *
class Fourier(Scene):
    n_vecteurs = 12
    def coefs(self, z, n):
        N = len(z)
        f = np.fft.fft(z) / N
        freq = np.fft.fftfreq(N, 1 / N)
        ordre = np.argsort(-np.abs(f))[:n]
        return [(int(freq[k]), f[k]) for k in ordre]
    def construct(self):
        chemin = Star(5, outer_radius=2.5).set_stroke(GREY, 1)
        echant = np.array([complex(*chemin.point_from_proportion(a)[:2]) for a in np.linspace(0, 1, 200, endpoint=False)])
        c = self.coefs(echant, self.n_vecteurs)
        print([(k, round(abs(v), 3)) for k, v in c[:4]])
        t = ValueTracker(0)
        def fleches():
            g, o = VGroup(), 0j
            for k, v in c:
                p = o + v * np.exp(2j * PI * k * t.get_value())
                g.add(Circle(abs(v), stroke_width=1, stroke_opacity=0.4).move_to([o.real, o.imag, 0]))
                g.add(Line([o.real, o.imag, 0], [p.real, p.imag, 0], stroke_width=2))
                o = p
            g.bout = np.array([o.real, o.imag, 0])
            return g
        f = always_redraw(fleches)
        trace = TracedPath(lambda: f[-1].get_end(), stroke_color=RED, stroke_width=3)
        self.add(chemin, f, trace)
        self.play(t.animate.set_value(1), run_time=6, rate_func=linear)
        self.wait(0.5)
