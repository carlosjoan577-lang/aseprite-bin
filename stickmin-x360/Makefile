# make xex | host | check PACK=stick.xpk
BOX2D_DIR ?= third_party/box2d
BOX2D_TAG := v2.4.1
OUT       ?= build
PACK      ?= stick.xpk

CORE  := src/pack.cpp src/sim.cpp src/draw.cpp
FLAGS := -std=c++17 -O2 -Wall -Wextra -ffp-contract=off -I$(BOX2D_DIR)/include -I$(BOX2D_DIR)/src
B2SRC  = $(shell find $(BOX2D_DIR)/src -name '*.cpp' ! -path '*/rope/*')

.PHONY: xex host ppc check clean
xex: $(OUT)/default.xex
host: $(OUT)/stick-host
ppc: $(OUT)/stick-ppc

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
# r13 and r2 belong to the console kernel, and nothing sets up small data areas.
XEXFLAGS := -mcpu=powerpc -mhard-float -mno-altivec -fno-pic -fno-pie -G0 -msdata=none \
            -ffixed-r2 -ffixed-r13 -fno-exceptions -fno-rtti -fno-threadsafe-statics -fno-stack-protector \
            -fno-asynchronous-unwind-tables -ffunction-sections -fdata-sections -U_FORTIFY_SOURCE -DNDEBUG

$(eval $(call objs,host,$(CXX),,ar))
$(eval $(call objs,ppc,$(PPC_PREFIX)g++,,$(PPC_PREFIX)ar))
$(eval $(call objs,xex,$(PPC_PREFIX)g++,$(XEXFLAGS),$(PPC_PREFIX)ar))

HOSTOBJ := pack.o sim.o draw.o main_host.o detmath.o libbox2d.a
WRAP    := -Wl,--wrap=sinf,--wrap=cosf,--wrap=sincosf,--wrap=atan2f
$(OUT)/stick-host: $(addprefix $(OUT)/host/,$(HOSTOBJ))
	$(CXX) $(WRAP) $^ -o $@
$(OUT)/stick-ppc: $(addprefix $(OUT)/ppc/,$(HOSTOBJ))
	$(PPC_PREFIX)g++ -static $(WRAP) $^ -o $@

$(OUT)/xex/kernel.o: src/xex/kernel.S
	@mkdir -p $(@D)
	$(PPC_PREFIX)gcc -mcpu=powerpc -c $< -o $@
$(OUT)/xex/rt.o: src/xex/rt.cpp $(wildcard src/xex/*.h)
	@mkdir -p $(@D)
	$(PPC_PREFIX)g++ $(FLAGS) $(XEXFLAGS) -ffreestanding -fno-tree-loop-distribute-patterns -c $< -o $@
$(OUT)/xex/main_xex.o: $(wildcard src/xex/*.h)
$(OUT)/xex/selftest.o: src/main_xex.cpp $(wildcard src/*.h src/xex/*.h)
	@mkdir -p $(@D)
	$(PPC_PREFIX)g++ $(FLAGS) $(XEXFLAGS) -DSTICK_SELFTEST -w -c $< -o $@

XEXOBJ := $(addprefix $(OUT)/xex/,kernel.o rt.o pack.o sim.o draw.o detmath.o libbox2d.a)
$(OUT)/stick.elf: $(OUT)/xex/main_xex.o $(XEXOBJ) src/xex/xex.ld
$(OUT)/selftest.elf: $(OUT)/xex/selftest.o $(XEXOBJ) src/xex/xex.ld
$(OUT)/stick.elf $(OUT)/selftest.elf:
	$(PPC_PREFIX)g++ -static -nostdlib -no-pie -Wl,--gc-sections,--build-id=none,-Map,$@.map $(WRAP) \
	  -T src/xex/xex.ld $(filter %.o %.a,$^) -lgcc -o $@
$(OUT)/default.xex: $(OUT)/stick.elf tools/mkxex.py
	python3 tools/mkxex.py $< -o $@
$(OUT)/selftest.xex: $(OUT)/selftest.elf tools/mkxex.py
	python3 tools/mkxex.py $< -o $@
$(OUT)/xexrun: tools/xexrun.cpp src/xex/kernel.h
	@mkdir -p $(@D)
	$(PPC_PREFIX)g++ -std=c++17 -O2 -Wall -fno-pie -no-pie -static -D_FILE_OFFSET_BITS=64 -Isrc $< -o $@ -pthread

check: host ppc $(OUT)/default.xex $(OUT)/selftest.xex $(OUT)/xexrun
	seq 0 14 | xargs -P4 -I{} sh tools/check.sh $(OUT) $(PACK) {}
	sh tools/check_xex.sh $(OUT) $(PACK)

clean:
	rm -rf $(OUT)
