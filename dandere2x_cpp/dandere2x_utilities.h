//
// Created by Tyler on 4/25/2021.
//

#ifndef CPP_REWORK_DANDERE2X_UTILITIES_H
#define CPP_REWORK_DANDERE2X_UTILITIES_H

#include <filesystem>
#include <string>

namespace dandere2x_utilities {

bool debug_enabled();

bool file_exists(const std::filesystem::path& name);

void wait_for_file(const std::filesystem::path& name);

}

#endif //CPP_REWORK_DANDERE2X_UTILITIES_H
