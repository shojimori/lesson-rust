# リポジトリ直下から各課を実行するための Makefile。
# 使い方:
#   make                        全課を順に実行
#   make lesson-00-hello-world 指定した課だけ実行
LESSONS := lesson-00-hello-world

.PHONY: all $(LESSONS)
all: $(LESSONS)

$(LESSONS):
	$(MAKE) -C $@ run
