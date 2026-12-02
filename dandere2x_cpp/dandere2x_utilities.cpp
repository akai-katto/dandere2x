//
// Created by Tyler on 5/10/2021.
//
#include "dandere2x_utilities.h"

#include "easyloggingpp/easylogging++.h"

#include <chrono>
#include <thread>

bool dandere2x_utilities::file_exists(const std::filesystem::path& name) {
    std::error_code error;
    return std::filesystem::exists(name, error);
}

void dandere2x_utilities::wait_for_file(const std::filesystem::path& name) {
    int count = 0;
    while (!file_exists(name)) {
        std::this_thread::sleep_for(std::chrono::milliseconds(100));
        ++count;
        if (count % 10 == 0) {
            LOG(WARNING) << "Waiting for file more than 1 sec: " << name.string() << std::endl;
            count = 0;
        }
    }
}

bool dandere2x_utilities::debug_enabled() {
    return false;
}
