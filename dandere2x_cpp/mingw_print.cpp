#include <cstdio>
#include <span>
#include <system_error>

// libstdc++ on MinGW declares these for std::print / std::println and then
// never defines them. Returning a null terminal makes println fall back to
// fwrite, which is the non-terminal path in <print>.
#if defined(_WIN32) && !defined(__CYGWIN__) && defined(__GLIBCXX__)

namespace std {

void* __open_terminal(FILE*) {
    return nullptr;
}

std::error_code __write_to_terminal(void*, std::span<char>) {
    return {};
}

}  // namespace std

#endif
