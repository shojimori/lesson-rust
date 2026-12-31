# リポジトリ直下から各課を実行するための Makefile。
# 使い方:
#   make                        全課を順に実行
#   make lesson-00-hello-world 指定した課だけ実行
#
# cargo (rustup) の解決:
#   PATH 上に cargo があればそれを使い、無ければ既知の rustup 配置を探して使う。
#   実行ユーザーや HOME には依存しない。ツールチェインの配置 (RUSTUP_HOME) は、
#   見つけた cargo の配置から導出して合わせる（root のように HOME が異なる
#   ユーザーでも、cargo の実体とツールチェインの対応がずれないようにするため）。
ifeq (,$(shell command -v cargo 2>/dev/null))
CARGO_HOME_DIR := $(shell for d in /home/muse/.cargo $(HOME)/.cargo; do if [ -x "$$d/bin/cargo" ]; then echo "$$d"; break; fi; done)
ifneq (,$(CARGO_HOME_DIR))
export PATH := $(CARGO_HOME_DIR)/bin:$(PATH)
export RUSTUP_HOME := $(CARGO_HOME_DIR:%/.cargo=%/.rustup)
endif
endif

LESSONS := lesson-00-hello-world lesson-01-ownership-and-borrowing lesson-02-lifetimes lesson-03-types-and-patterns lesson-04-traits-and-generics lesson-05-error-handling lesson-06-collections-and-strings lesson-07-iterators-and-closures lesson-08-modules-and-tests lesson-09-smart-pointers lesson-10-concurrency lesson-11-async-basics lesson-12-unsafe-and-macros lesson-13-epoll-http-server

.PHONY: all $(LESSONS)
all: $(LESSONS)

$(LESSONS):
	$(MAKE) -C $@ run
