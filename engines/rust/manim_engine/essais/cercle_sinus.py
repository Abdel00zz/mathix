from manim import *


class CercleEtSinus(Scene):
    def construct(self):
        self.axes_du_cercle()
        self.cercle_et_point()
        self.courbe()
        self.wait()

    def axes_du_cercle(self):
        x = Line(np.array([-6, 0, 0]), np.array([6, 0, 0]))
        y = Line(np.array([-4, -2, 0]), np.array([-4, 2, 0]))
        self.add(x, y)
        for i, nom in enumerate([r"\pi", r"2 \pi", r"3 \pi", r"4 \pi"]):
            self.add(MathTex(nom).next_to(np.array([-1 + 2 * i, 0, 0]), DOWN))
        self.origine = np.array([-4, 0, 0])
        self.depart = np.array([-3, 0, 0])

    def cercle_et_point(self):
        c = Circle(radius=1)
        c.move_to(self.origine)
        self.add(c)
        self.cercle = c

    def courbe(self):
        orbite, origine = self.cercle, self.origine
        p = Dot(radius=0.08, color=YELLOW)
        p.move_to(orbite.point_from_proportion(0))
        self.t = 0
        vitesse = 0.25

        def tourne(m, dt):
            self.t += dt * vitesse
            m.move_to(orbite.point_from_proportion(self.t % 1))

        def rayon():
            return Line(origine, p.get_center(), color=BLUE)

        def vers():
            return Line(p.get_center(), np.array([self.depart[0] + self.t * 4, p.get_center()[1], 0]), color=YELLOW_A, stroke_width=2)

        self.fil = VGroup()
        self.fil.add(Line(self.depart, self.depart))

        def suit():
            dernier = self.fil[-1]
            nouveau = Line(dernier.get_end(), np.array([self.depart[0] + self.t * 4, p.get_center()[1], 0]), color=YELLOW_D)
            self.fil.add(nouveau)
            return self.fil

        p.add_updater(tourne)
        self.add(p)
        self.add(orbite, always_redraw(rayon), always_redraw(vers), always_redraw(suit))
        self.wait(4)
        p.remove_updater(tourne)
