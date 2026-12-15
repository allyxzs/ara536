# ARA 536 — Escrita Criativa
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara536 demo

serve: build
	./bin/ara536 serve

grafico: build
	./bin/ara536 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara536 grafico /tmp/grafico-536.svg
	diff assets/grafico.svg /tmp/grafico-536.svg

clean:
	cargo clean
