.PHONY: paper
paper:
	latexmk -cd -pdf -interaction=nonstopmode -halt-on-error paper/paper.tex
