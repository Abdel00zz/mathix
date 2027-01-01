#! description {Chaque sommet du graphe porte son nombre de voisines. La formule d'Euler montre que la moyenne reste sous six. Il y a donc toujours une région qui a cinq voisines ou moins.}
class Cinq(Scene):
    def construct(self):
        k = 1.28 * TOUT
        V = [voisines(i) for i in range(16)]
        a = VGroup(*[Line(lieu(i, k), lieu(j, k), color=IVOIRE, stroke_width=4) for i in range(16) for j in V[i] if i < j]).set_opacity(0.55)
        s = VGroup(*[Dot(lieu(i, k), radius=0.3, color=TEINTES[0]).couche("point") for i in range(16)])
        n = VGroup(*[lettre(str(len(V[i])), 34, NUIT, lieu(i, k)) for i in range(16)])
        self.next_section("Écrivons sur chaque sommet son nombre de voisins. Voici ce que dit la formule d’Euler.")
        self.play(FadeIn(a), FadeIn(s), run_time=0.7)
        self.add_sound("glisse 2 5 3")
        self.play(FadeIn(n, lag_ratio=0.1), run_time=1.8)
        self.wait(2.2)

        self.next_section(r"\ligne[On a]{S-A+F=2}{La formule d’Euler, avec la face extérieure.}")
        self.add_sound("goutte 2")
        self.wait(3.2)
        self.next_section(r"\ligne[Or]{3F\leq 2A}{Une face a au moins trois côtés, et chaque arête borde deux faces.}")
        self.add_sound("goutte 3")
        self.wait(4.4)
        self.next_section(r"\ligne[Alors]{A\leq 3S-6}{On remplace F dans la première ligne.}")
        self.add_sound("goutte 4")
        self.wait(3.4)
        self.next_section(r"\resultat[Donc]{2A\leq 6S-12<6S}{}")
        self.add_sound("accord 2")
        self.wait(2.6)

        self.next_section("Le total des voisins vaut $2A$ : en moyenne, chaque sommet en a moins de six.")
        self.play(s.animate.scale(1.0), run_time=0.3)
        self.wait(4.2)

        self.next_section(r"\propriete{Toute carte a une région qui a \textbf{cinq} voisines ou moins.}")
        self.add_sound("accord 5")
        self.play(*[s[i].animate.set_color(TEINTES[1]) for i in range(16) if len(V[i]) <= 5], run_time=0.9)
        self.wait(3.4)

        self.next_section(r"\attention{Cela ne prouve \textbf{pas} encore qu’il suffit de quatre couleurs.}")
        self.add_sound("grave")
        self.wait(3.6)
