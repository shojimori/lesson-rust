# リポジトリ直下から各課を実行するための Makefile。
# 使い方:
#   make                        全課を順に実行
#   make lesson-00-hello-world 指定した課だけ実行
# cargo (rustup) が PATH に無い素のシェルからでも実行できるよう、先頭で PATH を補う
export PATH := $(or $(HOME),/home/muse)/.cargo/bin:$(PATH)

LESSONS := lesson-00-hello-world

.PHONY: all $(LESSONS)
all: $(LESSONS)

$(LESSONS):
	$(MAKE) -C $@ run
