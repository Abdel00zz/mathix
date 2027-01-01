#! description {Multiplier les nombres de possibilités.}
class Choix(Scene):
    def construct(self):
        self.next_section(r"Numérotons les boules. La première peut porter n’importe lequel des cinq numéros.")
        a = p(-3.24,0)
        def milieu(i):
            return p(-1.12, (2-i)*1.26)
        def bout(i,j):
            return p(2.9, (2-i)*1.26 + (1.5-j)*0.29)
        departs = VGroup(*[branche(a,milieu(i),0.1,0.3) for i in range(5)])
        self.add(point(a,OR))
        self.play(Create(departs),run_time=1.5)
        self.play(FadeIn(VGroup(*[boule(milieu(i),i<3,0.3,i+1) for i in range(5)]),lag_ratio=0.1),run_time=1)
        self.wait(2.5)

        self.next_section(r"Si le $1$ sort, quels numéros restent disponibles ?")
        def suites(i):
            L = VGroup()
            for j in range(4):
                n = j if j < i else j+1
                L.add(branche(milieu(i),bout(i,j),0.31,0.12,GRIS,GUIDE),boule(bout(i,j),n<3,0.115),nom(str(n+1),IVOIRE,bout(i,j)+p(0.38,0),22))
            return L
        self.play(FadeIn(cercle(milieu(0),0.39)),run_time=0.6)
        self.wait(1)
        self.play(FadeIn(suites(0),lag_ratio=0.1),run_time=1.5)
        self.wait(1.5)

        self.next_section(r"Il reste quatre possibilités. Suivons le chemin qui donne $1$ puis $4$.")
        def chemin(i,j):
            return VGroup(branche(a,milieu(i),0.1,0.32,OR,TRAIT),branche(milieu(i),bout(i,j),0.32,0.14,OR,TRAIT))
        self.play(Create(chemin(0,2)),run_time=1.6)
        self.wait(3.4)

        self.next_section(r"Quel que soit le premier numéro, quatre branches partent de lui.")
        for i in range(1,5):
            self.play(FadeIn(suites(i),lag_ratio=0.08),run_time=0.82)
        self.wait(2)

        self.next_section(r"\propriete{Si chacun des $a$ départs offre $b$ suites, l’arbre donne $a\times b$ chemins.}")
        self.play(*[FadeIn(cercle(milieu(i),0.39)) for i in range(1,5)],run_time=1)
        self.wait(4.8)

        self.next_section(r"\attention{Les $5\times4=20$ chemins distinguent l’ordre. Le chemin $(4,1)$ compte aussi.}")
        self.play(Create(chemin(3,0)),run_time=1.9)
        self.wait(3.5)
