# ARA 603 — Ponte de Mensagens
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara603 demo

serve: build
	./bin/ara603 serve

grafico: build
	./bin/ara603 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara603 grafico /tmp/grafico-603.svg
	diff assets/grafico.svg /tmp/grafico-603.svg

clean:
	cargo clean
