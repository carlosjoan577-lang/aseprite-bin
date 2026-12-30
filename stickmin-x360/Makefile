# make xex | host | check   PACK=stick.xpk MENU=menu.xpk CODE=code.xpk GEN=dir with the sources written by the exporter
BOX2D_DIR ?= third_party/box2d
BOX2D_TAG := v2.4.1
OUT       ?= build
PACK      ?= stick.xpk
MENU      ?= menu.xpk
CODE      ?= code.xpk
GEN       ?= gen

# Checkouts of https://github.com/xenosworks/xsdk and https://github.com/xenosworks/vulkan4xenon, and the compiler
# that xSDK's tools/toolchain/build.sh installs.
XSDK           ?= third_party/xsdk
V4X            ?= third_party/vulkan4xenon
XSDK_TOOLCHAIN ?= $(HOME)/xsdk-gcc
GLSLANG        ?= glslangValidator
TITLE          := --title-id 0x53445333 --title-name "Supreme Duelist Stickman"
XPREFIX        := $(XSDK_TOOLCHAIN)/bin/powerpc-xsdk-elf-

FLAGS := -std=c++17 -O2 -Wall -Wextra -ffp-contract=off -I$(BOX2D_DIR)/include -I$(BOX2D_DIR)/src -Isrc -I$(GEN) -I$(OUT)/shaders
B2SRC  = $(shell find $(BOX2D_DIR)/src -name '*.cpp' ! -path '*/rope/*')

.PHONY: xex host ppc check package clean
xex: $(OUT)/default.xex
host: $(OUT)/stick-host $(OUT)/menu-host
ppc: $(OUT)/stick-ppc

$(BOX2D_DIR)/include/box2d/box2d.h:
	git clone --depth 1 --branch $(BOX2D_TAG) https://github.com/erincatto/box2d $(BOX2D_DIR)
	sh tools/box2d_unity.sh $(BOX2D_DIR)

# $(1) = dir, $(2) = compiler, $(3) = flags
define objs
$(OUT)/$(1)/gen/%.o: $(GEN)/%.cpp $(GEN)/decl.h src/vm/cpu.h src/vm/vm.h
	@mkdir -p $$(@D)
	$(2) $(FLAGS) -w $(3) -c $$< -o $$@
$(OUT)/$(1)/%.o: src/%.cpp $(BOX2D_DIR)/include/box2d/box2d.h $(wildcard src/*.h src/vm/*.h)
	@mkdir -p $$(@D)
	$(2) $(FLAGS) $(3) -c $$< -o $$@
$(OUT)/$(1)/libbox2d.a: $(BOX2D_DIR)/include/box2d/box2d.h
	@mkdir -p $$(@D)/b2 && rm -f $$@
	@for f in $$(B2SRC); do echo "b2 $$$$f"; $(2) $(FLAGS) -w $(3) -c $$$$f -o $$(@D)/b2/$$$$(basename $$$$f .cpp).o || exit 1; done
	$(4) rcs $$@ $$(@D)/b2/*.o
endef

PPC_PREFIX ?= powerpc-linux-gnu-
XEXFLAGS := -std=gnu++17 -mcpu=cell -fno-pic -I$(XSDK)/include -I$(V4X)/include -I$(V4X)/third_party/vulkan-headers/include

$(eval $(call objs,host,$(CXX),,ar))
$(eval $(call objs,ppc,$(PPC_PREFIX)g++,,$(PPC_PREFIX)ar))
$(eval $(call objs,xex,$(XPREFIX)g++,$(XEXFLAGS),$(XPREFIX)ar))

HOSTOBJ := pack.o sim.o draw.o main_host.o detmath.o libbox2d.a
WRAP    := -Wl,--wrap=sinf,--wrap=cosf,--wrap=sincosf,--wrap=atan2f,--wrap=expf
VMOBJ   := ui.o vm/vm.o vm/unity.o $(addprefix gen/,$(notdir $(patsubst %.cpp,%.o,$(wildcard $(GEN)/*.cpp))))
$(OUT)/menu-host: $(addprefix $(OUT)/host/,menu_host.o detmath.o $(VMOBJ) libbox2d.a)
	$(CXX) $(WRAP) $^ -o $@
$(OUT)/stick-host: $(addprefix $(OUT)/host/,$(HOSTOBJ))
	$(CXX) $(WRAP) $^ -o $@
$(OUT)/stick-ppc: $(addprefix $(OUT)/ppc/,$(HOSTOBJ))
	$(PPC_PREFIX)g++ -static $(WRAP) $^ -o $@

# --- the XEX, on xSDK and Vulkan4Xenon
XSDK_LIB := $(XSDK)/build/libxsdk.a
V4X_LIB  := $(V4X)/build/libvulkan4xenon.a
$(XSDK_LIB) $(XSDK)/build/host/libxsc.so &:
	$(MAKE) -C $(XSDK) TOOLCHAIN=$(abspath $(XPREFIX)) build/libxsdk.a build/host/libxsc.so
$(V4X_LIB): $(XSDK_LIB)
	$(MAKE) -C $(V4X) XSDK=$(abspath $(XSDK)) TOOLCHAIN=$(abspath $(XPREFIX)) build/libvulkan4xenon.a

# The GPU's side runs on the PC too, on any Vulkan driver.
SHADERS := src/gpu/ui.vert src/gpu/image.frag src/gpu/text.frag
$(OUT)/shaders/ui_shaders.h $(OUT)/shaders/ui_shaders.c &: $(SHADERS) $(XSDK)/build/host/libxsc.so
	@mkdir -p $(@D)
	python3 $(V4X)/tools/build_shaders.py --xost $(XSDK)/xenos-toolchain --glslang $$(which $(GLSLANG)) \
	  --output $(OUT)/shaders/ui_shaders $(SHADERS)
SHADERFLAGS := -std=gnu17 -O2 -I$(XSDK)/include -I$(V4X)/include -I$(V4X)/third_party/vulkan-headers/include
$(OUT)/xex/ui_shaders.o: $(OUT)/shaders/ui_shaders.c
	@mkdir -p $(@D)
	$(XPREFIX)gcc $(SHADERFLAGS) -mcpu=cell -fno-pic -c $< -o $@
$(OUT)/host/ui_shaders.o: $(OUT)/shaders/ui_shaders.c
	@mkdir -p $(@D)
	$(CC) $(SHADERFLAGS) -c $< -o $@
$(OUT)/host/gpu/gpu.o $(OUT)/xex/gpu/gpu.o: $(OUT)/shaders/ui_shaders.h $(wildcard src/gpu/*.h)
$(OUT)/host/gpu/shot.o $(OUT)/host/menu_vulkan.o $(OUT)/xex/xbox/video.o: $(wildcard src/gpu/*.h)
$(OUT)/xex/main_xex.o $(OUT)/xex/xbox/platform.o $(OUT)/xex/xbox/video.o: $(wildcard src/xbox/*.h)
$(OUT)/host/menu_vulkan.o: src/menu_host.cpp $(wildcard src/*.h src/vm/*.h)
	$(CXX) $(FLAGS) -DSTICK_VULKAN -c $< -o $@
$(OUT)/menu-vulkan: $(addprefix $(OUT)/host/,menu_vulkan.o gpu/gpu.o gpu/shot.o ui_shaders.o detmath.o $(VMOBJ) libbox2d.a)
	$(CXX) $(WRAP) $^ -lvulkan -o $@
$(OUT)/xex/selftest.o: src/main_xex.cpp $(wildcard src/*.h src/vm/*.h src/xbox/*.h)
	@mkdir -p $(@D)
	$(XPREFIX)g++ $(FLAGS) $(XEXFLAGS) -DSTICK_SELFTEST -w -c $< -o $@

XEXOBJ := $(addprefix $(OUT)/xex/,xbox/platform.o pack.o sim.o draw.o detmath.o $(VMOBJ) libbox2d.a)
$(OUT)/default.elf: $(OUT)/xex/main_xex.o $(OUT)/xex/xbox/video.o $(OUT)/xex/gpu/gpu.o $(OUT)/xex/ui_shaders.o $(XEXOBJ) $(V4X_LIB) $(XSDK_LIB)
$(OUT)/selftest.elf: $(OUT)/xex/selftest.o $(XEXOBJ) $(XSDK_LIB)
$(OUT)/default.elf $(OUT)/selftest.elf:
	$(XPREFIX)g++ -mcpu=cell -fno-pic -static -nostdlib -T $(XSDK)/src/xsdk.ld -Wl,-Map,$@.map $(WRAP) \
	  $(filter-out $(XSDK_LIB),$^) -Wl,--start-group -lstdc++ $(XSDK_LIB) -lc -lm -lgcc -Wl,--end-group -o $@
	$(XPREFIX)objdump -d $@ | python3 $(XSDK)/tools/xenia_scan.py
$(OUT)/%.xex: $(OUT)/%.elf
	python3 $(XSDK)/tools/elf2xex.py $(TITLE) $< $@

# What goes to the console, with the notices the binary has to carry.
package: $(OUT)/default.xex
	rm -rf $(OUT)/SupremeDuelistX360 && mkdir -p $(OUT)/SupremeDuelistX360
	cp $(OUT)/default.xex $(PACK) $(MENU) $(CODE) $(OUT)/SupremeDuelistX360/
	cat $(XSDK)/THIRD_PARTY_NOTICES.md $(V4X)/THIRD_PARTY_NOTICES.md $(XSDK)/LICENSE $(V4X)/LICENSE \
	  $(BOX2D_DIR)/LICENSE > $(OUT)/SupremeDuelistX360/NOTICES.txt
	cd $(OUT) && rm -f SupremeDuelistX360.zip && zip -qr SupremeDuelistX360.zip SupremeDuelistX360

check: host ppc $(OUT)/default.xex $(OUT)/selftest.xex
	seq 0 14 | xargs -P4 -I{} sh tools/check.sh $(OUT) $(PACK) {}
	sh tools/check_xex.sh $(OUT) $(PACK) $(MENU) $(CODE) $(XSDK)

clean:
	rm -rf $(OUT)
