#! description {Une feuille quadrillée de parallélogrammes se referme d'un seul geste, puis se rouvre. La même forme sert de panneau solaire : elle part pliée et se déploie dans l'espace.}
GAMMA = 62 * DEGREES
# les quatre plis d'un sommet : trois montagnes dorées, une vallée corail
COULEURS = [((5, 3), OR), ((4, 4), CORAIL), ((3, 3), OR), ((4, 2), OR)]


def miura(t, n, m, l, recto, verso, bord):
    """Le pli de Miura. t va de 0, à plat, à un angle droit, refermé. Chaque parallélogramme garde ses côtés et ses angles."""
    som = sommets(t, n, m, l)
    return VGroup(*[facette([som(i, j), som(i + 1, j), som(i + 1, j + 1), som(i, j + 1)], recto, verso, bord) for i in range(n) for j in range(m)])


def sommets(t, n, m, l):
    """La place de chaque sommet, rang i et ligne j."""
    s, c, g = np.sin(t), np.cos(t), np.tan(GAMMA)
    q = np.sqrt(1 + c * c * g * g)
    H, S, L, V = l * s * np.sin(GAMMA), l * c * g / q, l * np.sqrt(1 - (s * np.sin(GAMMA)) ** 2), l / q

    def som(i, j):
        return p(S * (i - n / 2), L * (j - m / 2) + V * (i % 2 - 0.5), H * (j % 2 - 0.5))
    return som


class Miura(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=46 * DEGREES, theta=-66 * DEGREES, zoom=1.12 * TOUT)
        t = ValueTracker(0.12)
        g = always_redraw(lambda: miura(t.get_value(), 8, 6, 0.86, RECTO, VERSO, 1.6))
        self.next_section("Voici le pli de Miura : des parallélogrammes, tous identiques.")
        self.play(FadeIn(g), run_time=0.8)
        self.wait(2.4)

        self.next_section("On rapproche deux bords, et toute la feuille se referme d’un seul geste.")
        self.add_sound("glisse 2 6 4")
        self.play(t.animate.set_value(1.36), run_time=3.4, rate_func=DOUX)
        self.wait(0.8)

        self.next_section(r"\propriete{Un \textbf{seul} angle commande tous les autres.}")
        self.add_sound("accord 3")
        self.play(t.animate.set_value(0.75), run_time=2.0, rate_func=DOUX)
        self.play(t.animate.set_value(1.1), run_time=1.2, rate_func=DOUX)
        self.play(t.animate.set_value(0.75), run_time=1.2, rate_func=DOUX)

        self.next_section("À chaque sommet, quatre plis : trois d’une sorte, et un de l’autre.")
        self.move_camera(phi=30 * DEGREES, theta=-80 * DEGREES, zoom=1.38 * TOUT, run_time=2.0, rate_func=DOUX)
        A = sommets(0.75, 8, 6, 0.86)
        o = p(0, 0, 0.02)
        k = [Line(A(4, 3) + o, A(*q) + o, color=c, stroke_width=9) for q, c in COULEURS]
        self.add_sound("cloche 3")
        self.play(*[Create(x) for x in k], run_time=0.8)
        self.wait(2.0)

        self.next_section("Un panneau solaire part ainsi plié dans la fusée, puis il se déploie dans l’espace.")
        self.play(FadeOut(g, *k), run_time=0.4)
        self.set_camera_orientation(phi=58 * DEGREES, theta=-50 * DEGREES, zoom=1.06 * TOUT)
        t.set_value(1.47)
        h = always_redraw(lambda: miura(t.get_value(), 10, 8, 0.72, "#2457B3", "#F2B95E", 1.8))
        self.play(FadeIn(h), run_time=0.8)
        self.add_sound("glisse 2 7 5")
        self.move_camera(phi=44 * DEGREES, theta=-74 * DEGREES, added_anims=[t.animate.set_value(0.16)], run_time=5.0, rate_func=DOUX)
        self.wait(0.4)

        self.next_section("Ouvert, il couvre environ dix fois plus de surface.")
        self.wait(2.6)

        self.next_section("Des cartes, des tentes et des outils de chirurgie se plient aussi de cette façon.")
        self.add_sound("accord 5")
        self.play(t.animate.set_value(0.9), run_time=2.6, rate_func=DOUX)
        self.play(t.animate.set_value(0.3), run_time=2.2, rate_func=DOUX)
        self.wait(1.0)
