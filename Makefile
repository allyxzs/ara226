# ARA 226 — Cuidadores em Rede
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara226 demo

serve: build
	./bin/ara226 serve

grafico: build
	./bin/ara226 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara226 grafico /tmp/grafico-226.svg
	diff assets/grafico.svg /tmp/grafico-226.svg
	./bin/ara226 escala exemplo/rede-exemplo.json > /dev/null

clean:
	cargo clean
