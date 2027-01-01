#! description {Un cadre a seize sommets, trente-deux arêtes et seize faces : le compte donne zéro. On ajoute des faces, le cadre s'arrondit, et le compte donne encore zéro. Il dépend du trou, pas de la forme.}
def cadre(n, R, m=4, r=0.62, plat=0.0, clair=1.0, e=4.0):
    """Un anneau à facettes : n tranches autour du trou, m côtés dans une tranche."""
    k = np.cos(PI / m)
    P = []
    for i in range(n):
        a = TAU * i / n + PI / n
        for j in range(m):
            b = TAU * j / m + PI / m
            P.append(p((R + r * np.cos(b) / k) / np.cos(PI / n) * np.cos(a), (R + r * np.cos(b) / k) / np.cos(PI / n) * np.sin(a), r * np.sin(b) / k))
    F = [[m * i + j, m * ((i + 1) % n) + j, m * ((i + 1) % n) + (j + 1) % m, m * i + (j + 1) % m] for i in range(n) for j in range(m)]
    g = VGroup(*[facette([P[q] for q in f], FACE, clair) for f in F])
    t = VGroup(*[Line(P[a] + p(0, 0, 0.012), P[b] + p(0, 0, 0.012), color=IVOIRE, stroke_width=e) for a, b in aretes(F)])
    return VGroup(g, t), P


class Trou(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=54 * DEGREES, theta=-62 * DEGREES, zoom=1.12 * TOUT)
        g, P = cadre(4, 1.45, clair=0.6)
        self.next_section("Voici un cadre. Toutes ses faces sont des polygones, mais il est percé.")
        self.play(FadeIn(g), run_time=0.8)
        self.add_sound("glisse 2 5 3")
        self.play(Rotate(g, 0.8, axis=OUT, about_point=ORIGIN), run_time=3.0, rate_func=DOUX)
        self.wait(0.4)

        self.next_section("Il a $16$ sommets, $32$ arêtes et $16$ faces.")
        c, s = np.cos(0.8), np.sin(0.8)
        q = VGroup(*[perle(p(c * a[0] - s * a[1], s * a[0] + c * a[1], a[2]), OR, 0.1) for a in P])
        self.add_sound("cloche 3")
        self.play(FadeIn(q, lag_ratio=0.05), run_time=1.0)
        self.move_camera(theta=-34 * DEGREES, run_time=2.4, rate_func=DOUX)

        self.next_section(r"\attention{Avec un trou, le compte change : \textbf{$S-A+F=16-32+16=0$}.}")
        self.add_sound("grave")
        self.wait(4.4)

        self.next_section("Ajoutons des faces : le cadre s’arrondit. Le compte donne encore $0$.")
        self.play(FadeOut(q), run_time=0.3)
        h = g
        for n, m in ((6, 5), (9, 7), (14, 10)):
            f, v = cadre(n, 1.6, m, 0.62, e=3.4)
            self.add_sound(f"goutte {n // 3}")
            self.play(FadeOut(h), FadeIn(f), run_time=0.5)
            h = f
            self.play(Rotate(h, 0.25, axis=OUT, about_point=ORIGIN), run_time=0.9, rate_func=DOUX)
        self.wait(0.4)

        self.next_section(r"\propriete{Avec $t$ trous : \textbf{$S-A+F=2-2t$}. La forme ne compte pas, seuls les trous comptent.}")
        self.add_sound("accord 3")
        self.play(Rotate(h, 0.9, axis=OUT, about_point=ORIGIN), run_time=5.4, rate_func=DOUX)

        self.next_section("Les logiciels de dessin en 3D s’en servent pour vérifier leurs modèles.")
        self.add_sound("accord 5")
        self.move_camera(phi=30 * DEGREES, theta=-10 * DEGREES, run_time=3.4, rate_func=DOUX)
        self.wait(0.8)
