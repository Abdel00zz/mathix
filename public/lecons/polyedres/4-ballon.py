#! description {On coupe les douze pointes d'un solide à vingt faces : il devient un ballon de football, avec douze pentagones et vingt hexagones. Une molécule de carbone a la même forme.}
class Ballon(ThreeDScene):
    def construct(self):
        P, F = icosaedre(2.15)
        E = aretes(F)
        V = [sorted([b if a == i else a for a, b in E if i in (a, b)]) for i in range(12)]
        R = []
        for i in range(12):
            n = unite(P[i])
            u = unite(P[V[i][0]] - n * np.dot(P[V[i][0]], n))
            v = np.cross(n, u)
            R.append(sorted(V[i], key=lambda j: float(np.arctan2(np.dot(P[j], v), np.dot(P[j], u)))))

        def sur(i, j, x):
            return P[i] + (P[j] - P[i]) * x

        def ballon(x, trait="#2A4B86", e=4.5):
            g = VGroup()
            for a, b, c in F:
                g.add(facette([sur(a, b, x), sur(b, a, x), sur(b, c, x), sur(c, b, x), sur(c, a, x), sur(a, c, x)], IVOIRE))
            for i in range(12):
                g.add(facette([sur(i, j, x) for j in R[i]], CORAIL))
                for k in range(5):
                    g.add(Line(1.006 * sur(i, R[i][k], x), 1.006 * sur(i, R[i][(k + 1) % 5], x), color=trait, stroke_width=e))
            for a, b in E:
                g.add(Line(1.006 * sur(a, b, x), 1.006 * sur(b, a, x), color=trait, stroke_width=e))
            return g
        self.set_camera_orientation(phi=70 * DEGREES, theta=-58 * DEGREES, zoom=1.2 * TOUT)
        x = ValueTracker(0.002)
        g = always_redraw(lambda: ballon(x.get_value()))
        self.next_section("Ce solide a douze pointes. Coupons-les toutes : voici un ballon de football.")
        self.add(g)
        self.wait(1.2)
        self.add_sound("glisse 6 2 4")
        self.move_camera(theta=-30 * DEGREES, added_anims=[x.animate.set_value(1 / 3)], run_time=3.2, rate_func=DOUX)
        self.remove(g)
        b = ballon(1 / 3)
        self.add(b)
        self.wait(0.6)

        self.next_section(r"\application{Ce ballon a $12$ pentagones et $20$ hexagones. Combien a-t-il de sommets ?}")
        self.move_camera(theta=-8 * DEGREES, run_time=3.4, rate_func=DOUX)
        self.wait(0.8)

        self.next_section("Chaque arête borde deux faces : en comptant les côtés, on la compte deux fois.")
        i, j = 0, R[0][0]
        a, c = sur(i, j, 1 / 3), sur(j, i, 1 / 3)
        best = max(E, key=lambda e: float(np.dot(P[e[0]] + P[e[1]], p(np.cos(-8 * DEGREES), np.sin(-8 * DEGREES), 0.35))))
        a, c = sur(best[0], best[1], 1 / 3), sur(best[1], best[0], 1 / 3)
        self.add_sound("cloche 3")
        self.play(Create(Line(1.012 * a, 1.012 * c, color="#D9563D", stroke_width=15)), run_time=0.7)
        self.wait(2.9)

        self.next_section(r"\ligne[On a]{2A=12\times 5+20\times 6}{On compte les côtés de toutes les faces.}")
        self.add_sound("goutte 2")
        self.wait(3.0)
        self.next_section(r"\ligne{\iff A=90}{Cent quatre-vingts côtés, donc quatre-vingt-dix arêtes.}")
        self.add_sound("goutte 3")
        self.wait(2.8)
        self.next_section(r"\ligne[Or]{S=A-F+2}{C’est la formule d’Euler, et il y a trente-deux faces.}")
        self.add_sound("goutte 4")
        self.wait(2.8)
        self.next_section(r"\resultat[Donc]{S=90-32+2=60}{}")
        self.add_sound("accord 2")
        self.move_camera(theta=20 * DEGREES, run_time=2.2, rate_func=DOUX)

        self.next_section("Une molécule de carbone a la même forme : un atome à chaque sommet.")
        self.play(FadeOut(b), run_time=0.4)
        self.clear()
        m = VGroup()
        for i in range(12):
            for k in range(5):
                m.add(Line(sur(i, R[i][k], 1 / 3), sur(i, R[i][(k + 1) % 5], 1 / 3), color="#B9CCE8", stroke_width=6))
        for a, c in E:
            m.add(Line(sur(a, c, 1 / 3), sur(c, a, 1 / 3), color="#B9CCE8", stroke_width=6))
            m.add(perle(sur(a, c, 1 / 3), OR, 0.13), perle(sur(c, a, 1 / 3), OR, 0.13))
        self.add_sound("accord 5")
        self.play(FadeIn(m), run_time=0.6)
        self.move_camera(theta=62 * DEGREES, run_time=3.6, rate_func=DOUX)
