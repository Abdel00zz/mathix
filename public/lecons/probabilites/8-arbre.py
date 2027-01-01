#! description {Multiplier sur une branche, additionner les chemins.}
class Arbre(Scene):
    def construct(self):
        self.next_section(r"Il y a trois rouges et deux bleues. Les deux premières branches portent $\dfrac35$ et $\dfrac25$.")
        a = p(-3.15,0)
        r, b = p(-0.74,1.55),p(-0.74,-1.55)
        fins = [p(2.72,y) for y in [2.55,0.59,-0.59,-2.55]]
        def chemin(x,y,t,c):
            return VGroup(branche(x,y,0.34,0.34,c,CONSTRUIT),MathTex(t, color=IVOIRE, font_size=35).move_to((x+y)/2+p(0,0.56 if y[1]>x[1] else -0.56)))
        self.add(point(a,OR))
        self.play(FadeIn(boule(r)),FadeIn(boule(b,False)),FadeIn(chemin(a,r,r"\frac35",CORAIL)),FadeIn(chemin(a,b,r"\frac25",CIEL)),run_time=1.7)
        self.wait(3.4)

        self.next_section(r"Après une rouge, il reste deux rouges et deux bleues. Chaque couleur a une chance sur deux.")
        def reste(y,rouges):
            return VGroup(*[boule(p(-1.33+0.395*i,y),i<rouges,0.168) for i in range(4)])
        self.play(FadeIn(reste(2.64,2)),run_time=0.7)
        self.play(*[FadeIn(chemin(r,fins[i],r"\frac24",GRIS)) for i in [0,1]],FadeIn(boule(fins[0])),FadeIn(boule(fins[1],False)),run_time=1.1)
        self.wait(3.5)

        self.next_section(r"Après une bleue, il reste trois rouges et une bleue. Les branches changent.")
        self.play(FadeIn(reste(-2.64,3)),run_time=0.7)
        self.play(FadeIn(chemin(b,fins[2],r"\frac34",GRIS)),FadeIn(chemin(b,fins[3],r"\frac14",GRIS)),FadeIn(boule(fins[2])),FadeIn(boule(fins[3],False)),run_time=1.2)
        self.wait(3.3)

        self.next_section(r"\propriete{On multiplie le long d’un chemin. $P(A\cap B)=P(A)\,P_A(B)$ si $P(A)>0$.}")
        def trace(x,y):
            return branche(x,y,0.34,0.34,OR,FORT)
        self.play(Create(trace(a,r)),run_time=1.1)
        self.play(Create(trace(r,fins[1])),run_time=1.1)
        self.wait(3.5)

        self.next_section(r"Rouge puis bleue donne $\dfrac35\times\dfrac24$. Bleue puis rouge donne $\dfrac25\times\dfrac34$.")
        self.play(Create(trace(a,b)),run_time=1.1)
        self.play(Create(trace(b,fins[2])),run_time=1.1)
        self.wait(3.5)

        self.next_section(r"\application{Ces chemins sont incompatibles. Leur somme vaut $\dfrac6{20}+\dfrac6{20}=$ \textbf{$0{,}6$}. Voilà le résultat du pari !}")
        self.play(*[FadeIn(cercle(fins[i])) for i in [1,2]],run_time=0.9)
        self.wait(1.8)
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.5)
        self.play(*[FadeIn(paire(i,j,p((n%5-2)*1.37,0.81-1.62*int(n/5)),0.245)) for n,(i,j) in enumerate([(0,3),(0,4),(1,3),(1,4),(2,3),(2,4),(0,1),(0,2),(1,2),(3,4)])],run_time=0.8)
        self.play(*[FadeIn(segment(p((n%5-2)*1.37-0.48,0.31-1.62*int(n/5)),p((n%5-2)*1.37+0.48,0.31-1.62*int(n/5)),OR,TRAIT)) for n in range(6)],run_time=0.7)
        self.wait(2)
