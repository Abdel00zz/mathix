#! description {Une région est bloquée entre quatre voisines de quatre couleurs. On suit une chaîne de deux couleurs, on échange ces deux couleurs, et une couleur se libère. Avec cinq voisines, l'idée ne suffit plus.}
CHAINE = [8, 2, 7, 15]


class Kempe(Scene):
    def construct(self):
        k = 1.28 * TOUT
        avant = list(COULEUR)
        for i in CHAINE:
            avant[i] = 2 - COULEUR[i]  # le bleu et le corail échangés
        g = {i: region(i, VIDE if i == 10 else TEINTES[avant[i]], k=k) for i in range(16)}

        def bord(i, c=IVOIRE, e=6):
            return VMobject(stroke_color=c, stroke_width=e, fill_opacity=0).set_points_as_corners([k * q for a, b in cotes(REGIONS[i]) for q in frontiere(a, b)]).set_glow(0.25, 0.5)
        self.next_section("Cette région a quatre voisines, de quatre couleurs. Aucune couleur n’est libre.")
        self.play(FadeIn(VGroup(*g.values())), run_time=0.7)
        b = bord(10)
        self.add_sound("cloche 2")
        self.play(Create(b), run_time=0.8)
        self.play(*[g[i].animate.set_opacity(0.3) for i in range(16) if i not in (10, 0, 8, 11, 13)], run_time=0.6)
        self.wait(2.4)

        self.next_section(r"\definition{Une \textbf{chaîne de Kempe} relie des régions de deux couleurs seulement.}")
        self.play(*[g[i].animate.set_opacity(0.3) for i in (0, 11, 13)], run_time=0.5)
        for i in (8, 2, 7, 15):
            self.add_sound(f"goutte {2 + avant[i]}")
            self.play(g[i].animate.set_opacity(1.0), run_time=0.5)
        self.wait(2.2)

        self.next_section("Échangeons ses deux couleurs, le corail et le bleu. La carte reste bien coloriée.")
        self.add_sound("glisse 3 6 3")
        self.play(*[FadeIn(region(i, TEINTES[COULEUR[i]], k=k)) for i in CHAINE], run_time=1.4)
        self.bring_to_front(b)
        self.play(*[g[i].animate.set_opacity(1.0) for i in range(16) if i != 10 and i not in CHAINE], run_time=0.8)
        self.wait(2.4)

        self.next_section("Le corail ne touche plus la région vide. Elle peut le prendre.")
        self.add_sound("accord 5")
        self.play(FadeIn(region(10, TEINTES[2], k=k)), run_time=1.0)
        self.play(FadeOut(b), run_time=0.4)
        self.wait(1.8)

        self.next_section(r"\attention{Avec cinq voisines, deux échanges peuvent se gêner. La preuve de $1879$ était \textbf{fausse}.}")
        self.clear()
        B, O, C, V = TEINTES
        q = couronne(5, [B, O, C, O, V], VIDE, (0.95 * ou(1, 0.95), 2.3 * ou(1, 0.95)))
        self.add_sound("grave")
        self.play(FadeIn(q), run_time=0.7)
        self.wait(4.6)

        self.next_section("L’erreur est restée cachée onze ans. Mais l’idée prouve que cinq couleurs suffisent toujours.")
        self.add_sound("cloche 4")
        self.play(q[5].animate.set_fill(IVOIRE), run_time=0.9)
        self.wait(4.2)
