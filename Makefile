.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1403 demo
serve: build
	./bin/ara1403 serve
grafico: build
	./bin/ara1403 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1403 grafico /tmp/ara1403-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1403-grafico-check.svg
	./bin/ara1403 demo > /dev/null
	./bin/ara1403 plan exemplo/consulta.json > /dev/null
clean:
	cargo clean
