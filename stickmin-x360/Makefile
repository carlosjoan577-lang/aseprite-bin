# make host | check PACK=stick.xpk | xenon
BOX2D_DIR ?= third_party/box2d
BOX2D_TAG := v2.4.1
OUT       ?= build
PACK      ?= stick.xpk

CORE  := src/pack.cpp src/sim.cpp src/draw.cpp
FLAGS := -std=c++17 -O2 -Wall -Wextra -ffp-contract=off -I$(BOX2D_DIR)/include -I$(BOX2D_DIR)/src
B2SRC  = $(shell find $(BOX2D_DIR)/src -name '*.cpp' ! -path '*/rope/*')

.PHONY: host ppc xenon check clean
host: $(OUT)/stick-host
ppc: $(OUT)/stick-ppc
xenon: $(OUT)/stick.elf32

$(BOX2D_DIR)/include/box2d/box2d.h:
	git clone --depth 1 --branch $(BOX2D_TAG) https://github.com/erincatto/box2d $(BOX2D_DIR)

# $(1) = dir, $(2) = compiler, $(3) = flags
define objs
$(OUT)/$(1)/%.o: src/%.cpp $(BOX2D_DIR)/include/box2d/box2d.h $(wildcard src/*.h)
	@mkdir -p $$(@D)
	$(2) $(FLAGS) $(3) -c $$< -o $$@
$(OUT)/$(1)/libbox2d.a: $(BOX2D_DIR)/include/box2d/box2d.h
	@mkdir -p $$(@D)/b2 && rm -f $$@
	@for f in $$(B2SRC); do echo "b2 $$$$f"; $(2) $(FLAGS) -w $(3) -c $$$$f -o $$(@D)/b2/$$$$(basename $$$$f .cpp).o || exit 1; done
	$(4) rcs $$@ $$(@D)/b2/*.o
endef

PPC_PREFIX ?= powerpc-linux-gnu-
XE         ?= xenon-
DEVKITXENON ?= /usr/local/xenon
export PATH := $(PATH):$(DEVKITXENON)/bin
XEFLAGS := -DXENON -m32 -mcpu=cell -maltivec -fno-pic -mpowerpc64 -mhard-float -fno-exceptions -fno-rtti \
           -ffunction-sections -fdata-sections -I$(DEVKITXENON)/usr/include

$(eval $(call objs,host,$(CXX),,ar))
$(eval $(call objs,ppc,$(PPC_PREFIX)g++,,$(PPC_PREFIX)ar))
$(eval $(call objs,xenon,$(XE)g++,$(XEFLAGS),$(XE)ar))

HOSTOBJ := pack.o sim.o draw.o main_host.o detmath.o libbox2d.a
WRAP    := -Wl,--wrap=sinf,--wrap=cosf,--wrap=sincosf,--wrap=atan2f
$(OUT)/stick-host: $(addprefix $(OUT)/host/,$(HOSTOBJ))
	$(CXX) $(WRAP) $^ -o $@
$(OUT)/stick-ppc: $(addprefix $(OUT)/ppc/,$(HOSTOBJ))
	$(PPC_PREFIX)g++ -static $(WRAP) $^ -o $@
$(OUT)/stick.elf: $(addprefix $(OUT)/xenon/,pack.o sim.o draw.o main_xenon.o libbox2d.a)
	$(XE)g++ $(XEFLAGS) -Wl,--gc-sections -Wl,-Map,$@.map $^ -L$(DEVKITXENON)/xenon/lib/32 \
	  -L$(DEVKITXENON)/usr/lib -lfat -lxenon -lm -n -T $(DEVKITXENON)/app.lds -o $@
$(OUT)/stick.elf32: $(OUT)/stick.elf
	$(XE)objcopy -O elf32-powerpc --adjust-vma 0x80000000 $< $@
	$(XE)strip $@

check: host ppc
	seq 0 14 | xargs -P4 -I{} sh tools/check.sh $(OUT) $(PACK) {}

clean:
	rm -rf $(OUT)
