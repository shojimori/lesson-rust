# cargo (rustup) が PATH に無い素のシェルからでも実行できるよう、先頭で PATH を補う
export PATH := $(or $(HOME),/home/muse)/.cargo/bin:$(PATH)

run:
	cargo run

build:
	cargo build

clean:
	cargo clean

.PHONY: run build clean
