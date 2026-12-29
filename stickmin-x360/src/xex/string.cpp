// std::string for the XEX build, which links no libstdc++. rt.cpp is compiled freestanding and cannot include it.
#include <string>

template class std::basic_string<char>;
