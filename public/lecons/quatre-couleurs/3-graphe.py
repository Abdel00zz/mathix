#! description {Un point se pose dans chaque région, et une ligne relie deux régions voisines. La carte devient un graphe. Ses points prennent les couleurs de la carte, puis deviennent des antennes.}
class Graphe(Scene):
    def construct(self):
        k = 1.28 * TOUT
        g = VGroup(*[region(i, TEINTES[COULEUR[i]], k=k) for i in range(16)])
        E = [(i, j) for i in range(16) for j in voisines(i) if i < j]
        self.next_section("Posons un point dans chaque région. Relions deux points quand leurs régions sont voisines.")
        self.play(FadeIn(g), run_time=0.6)
        s = VGroup(*[Dot(lieu(i, k), radius=0.12, color=IVOIRE).couche("point") for i in range(16)])
        self.add_sound("cloche 2")
        self.play(FadeIn(s, lag_ratio=0.1), g.animate.set_opacity(0.45), run_time=1.4)
        a = VGroup(*[Line(lieu(i, k), lieu(j, k), color=IVOIRE, stroke_width=4) for i, j in E])
        self.add_sound("glisse 2 6 3")
        self.play(Create(a, lag_ratio=0.08), run_time=3.0)
        self.wait(0.8)

        self.next_section(r"\definition{Un \textbf{graphe} est fait de points, les sommets, reliés par des arêtes.}")
        self.play(g.animate.set_opacity(0.0), run_time=1.2)
        self.remove(g)
        self.wait(3.4)

        self.next_section("Colorier la carte, c’est colorier les sommets. Une arête joint toujours deux couleurs différentes.")
        gros = VGroup(*[Dot(lieu(i, k), radius=0.24, color=TEINTES[COULEUR[i]]).set_glow(0.3, 0.45).couche("point") for i in range(16)])
        for c in range(4):
            self.add_sound(f"goutte {2 + c}")
            self.play(*[FadeIn(gros[i]) for i in range(16) if COULEUR[i] == c], run_time=0.6)
        self.wait(2.4)

        self.next_section(r"\propriete{Les arêtes ne se croisent pas : on dit que ce graphe est \textbf{planaire}.}")
        self.add_sound("accord 3")
        self.play(a.animate.set_stroke(width=7), run_time=0.8)
        self.play(a.animate.set_stroke(width=4), run_time=0.8)
        self.wait(2.8)

        self.next_section(r"\application{Relions les antennes qui se gênent. Une couleur devient une fréquence.}")
        self.play(a.animate.set_opacity(0.25), run_time=0.5)
        for c in (1, 3, 0, 2):
            o = VGroup(*[Circle(radius=0.3, color=TEINTES[c], stroke_width=5, fill_opacity=0).move_to(lieu(i, k)) for i in range(16) if COULEUR[i] == c])
            self.add_sound(f"cloche {2 + c}")
            self.play(*[x.animate.scale(2.6).set_stroke(opacity=0) for x in o], run_time=1.1)
        self.wait(0.6)
