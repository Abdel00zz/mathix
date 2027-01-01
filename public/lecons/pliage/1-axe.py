#! description {Le coin d'une feuille se rabat, puis se rouvre. Le point A est arrivé en A'. Le pli coupe le segment [AA'] en son milieu, à angle droit. Pour finir, une feuille quadrillée porte un pli et un point P.}
#! point M dans -2.7:2.7 -2.7:2.7 pas 0.675
class Axe(ThreeDScene):
    def construct(self):
        C = [p(-2, -2), p(2, -2), p(2, 2), p(-2, 2)]
        A, B = p(-2, -1.2), p(1.4, 2)
        self.set_camera_orientation(phi=48 * DEGREES, theta=-76 * DEGREES, zoom=1.3 * TOUT)
        a = ValueTracker(0.0)
        X = p(-1.35, 1.35)
        Y = image(X, A, B)

        def dehors(q):
            return tourne(q, A, B, a.get_value())
        f = always_redraw(lambda: pliee(C, A, B, a.get_value()))
        x = always_redraw(lambda: point(dehors(X), OR, 0.1))
        self.next_section("Rabattons le coin de cette feuille. Elle garde une trace droite : le pli.")
        self.add(f, x)
        self.wait(1.2)
        self.add_sound("glisse 2 5 2")
        self.play(a.animate.set_value(PLAT), run_time=2.2, rate_func=DOUX)
        self.wait(1.0)

        self.next_section("Le point $A$ arrive en $A'$. Ouvrons la feuille pour les voir tous les deux.")
        y = point(Y, CORAIL, 0.1)
        self.play(GrowFromCenter(y), run_time=0.4)
        d = ligne(A, B)
        self.add(d)
        self.add_sound("glisse 5 2 2")
        self.play(a.animate.set_value(0.0), run_time=2.0, rate_func=DOUX)
        self.move_camera(phi=0, theta=-90 * DEGREES, zoom=1.35, run_time=1.4, rate_func=DOUX)
        l = VGroup(lettre("A", 40, OR, X + p(-0.28, 0.2)), lettre("A'", 40, CORAIL, Y + p(0.32, -0.16)))
        self.play(FadeIn(l), run_time=0.5)

        self.next_section(r"\definition{Plier, c’est faire une \textbf{symétrie}. Le pli est l’axe, et $A'$ est le symétrique de $A$.}")
        self.add_sound("accord 1")
        m = (X + Y) / 2
        s = tirets(X, Y, IVOIRE)
        self.play(Create(s), run_time=1.2)
        self.wait(3.4)

        self.next_section(r"\propriete{Le pli est la \textbf{médiatrice} du segment $[AA']$.}")
        self.add_sound("accord 3")
        e = droit(m, Y, B)
        self.play(Create(e), run_time=0.6)
        k = VGroup(marque(X, m), marque(m, Y))
        self.play(FadeIn(k), run_time=0.6)
        self.wait(2.6)

        self.next_section("Un pli ne déforme rien. Il garde les longueurs et les angles.")
        T = [p(-1.7, -0.45), p(-1.7, 0.75), p(-0.75, 0.75)]
        t = [ligne(T[i], T[(i + 1) % 3], OR, 6) for i in range(3)]
        U = [image(q, A, B) for q in T]
        u = [ligne(U[i], U[(i + 1) % 3], CORAIL, 6) for i in range(3)]
        self.play(FadeOut(s, k, l, x, y, e), run_time=0.4)
        self.play(*[Create(o) for o in t], run_time=0.8)
        self.add_sound("goutte 4")
        self.play(*[TransformFromCopy(o, w) for o, w in zip(t, u)], run_time=1.4, rate_func=DOUX)
        self.wait(2.0)

        self.next_section("Voici un autre pli, et un point $P$. Où arrive $P$ quand on rabat la feuille ?")
        k = 1.35  # la feuille prend sa taille vraie : le point tiré se lit dans le même repère
        n = 0.5 * k
        g = VGroup(*[Line(p(n * i, -2 * k, 0.02), p(n * i, 2 * k, 0.02), color=IVOIRE, stroke_width=1.6, stroke_opacity=0.35) for i in range(-3, 4)],
                   *[Line(p(-2 * k, n * i, 0.02), p(2 * k, n * i, 0.02), color=IVOIRE, stroke_width=1.6, stroke_opacity=0.35) for i in range(-3, 4)])
        self.play(FadeOut(*t, *u, d), run_time=0.4)
        self.remove(f)
        self.set_camera_orientation(zoom=1.0)
        self.add(facette([k * q for q in C]))
        self.play(FadeIn(g), run_time=0.5)
        self.add_sound("cloche 3")
        self.play(Create(ligne(k * p(-2, -1), k * p(1, 2))), run_time=0.8)
        P = k * p(-1.5, 1.5)
        self.play(GrowFromCenter(point(P, OR, 0.1)), FadeIn(lettre("P", 40, OR, P + p(-0.26, 0.24))), run_time=0.5)
        self.wait(1.6)
        M = Dot(k * p(1, 0.5) + p(0, 0, 0.001), radius=0.12, color=IVOIRE).set_glow(0.24, 0.46).couche("devant")
        self.play(GrowFromCenter(M), run_time=0.4)
