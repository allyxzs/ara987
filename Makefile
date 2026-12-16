# ARA 987 — Justiça Algorítmica
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara987 demo

grafico: build
	./bin/ara987 grafico assets/grafico.svg

serve: build
	./bin/ara987 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara987 grafico /tmp/grafico-987.svg
	diff assets/grafico.svg /tmp/grafico-987.svg
	./bin/ara987 demo > /dev/null
	./bin/ara987 auditar exemplo/decisoes.json > /dev/null
	./bin/ara987 contestar D065 dado incorreto > /dev/null

clean:
	cargo clean
