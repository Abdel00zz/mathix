from manim import *


class Dessin(Scene):
    def construct(self):
        tz = TikZ(r"""\begin{tikzpicture}[scale=1.2]
          \draw[step=1,gray!30,thin] (-2,-1) grid (3,3);
          \draw[->,thick] (-2,0) -- (3,0) node[right] {$x$};
          \draw[->,thick] (0,-1) -- (0,3) node[above] {$y$};
          \coordinate (A) at (0,0); \coordinate (B) at (2,0); \coordinate (C) at (0.6,2);
          \filldraw[fill=blue!15,draw=blue,very thick] (A) -- (B) -- (C) -- cycle;
          \draw[red,dashed] (C) -- (C |- A) node[below] {$H$};
          \draw[orange] (0.6,0.8) circle (0.7);
          \draw (0.4,0) arc (0:73:0.4) node[midway,right] {$\alpha$};
          \fill (A) circle (2pt) (B) circle (2pt) (C) circle (2pt);
          \draw[->,teal,bend left] (2,1) to[bend left=40] (3,2);
          \draw[purple] (-1.5,-0.5) .. controls (-1,1) and (0,1) .. (0.5,-0.5);
        \end{tikzpicture}""")
        self.play(Write(tz), run_time=3)
        self.play(tz.animate.scale(0.6).to_edge(LEFT))
        self.play(Transform(tz, Circle()))
