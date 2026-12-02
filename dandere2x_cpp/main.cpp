#include "plugins/predictive_frame/PredictiveFrame.h"

#define STB_IMAGE_WRITE_IMPLEMENTATION
#define STB_IMAGE_IMPLEMENTATION

#include "frame/external_headers/stb_image_write.h"
#include "frame/external_headers/stb_image.h"

#include <charconv>
#include <filesystem>
#include <format>
#include <memory>
#include <print>
#include <stdexcept>
#include <string>
#include <string_view>
#include <system_error>

#include "driver.h"
#include "easyloggingpp/easylogging++.h"
#include "evaluator/MSE_Function.h"
#include "evaluator/SSIM_Function.h"
#include "plugins/block_plugins/block_matching/ExhaustiveSearch.h"

namespace {

int parse_int(std::string_view text, std::string_view name) {
    int value = 0;
    const char* begin = text.data();
    const char* end = begin + text.size();
    const auto [ptr, ec] = std::from_chars(begin, end, value);
    if (ec != std::errc{} || ptr != end) {
        throw std::invalid_argument(std::format("invalid integer for {}: {}", name, text));
    }
    return value;
}

}  // namespace

std::unique_ptr<AbstractBlockMatch> get_block_matcher(std::string_view block_matcher_arg) {
    if (block_matcher_arg == "exhaustive") {
        return std::make_unique<ExhaustiveSearch>();
    }

    throw std::logic_error("no valid block matcher selected");
}

std::unique_ptr<AbstractEvaluator> get_evaluator(std::string_view evaluator_arg) {
    if (evaluator_arg == "mse") {
        return std::make_unique<MSE_FUNCTIONS>();
    }

    if (evaluator_arg == "ssim") {
        return std::make_unique<SSIM_Function>();
    }

    throw std::logic_error("no valid evaluator selected");
}

INITIALIZE_EASYLOGGINGPP

int main(int argc, char** argv) {
    if (argc < 8) {
        std::println(stderr, "usage: {} <workspace> <frame_count> <block_size> <matcher> <evaluator> <quality> <bleed>",
                     argv[0]);
        return 1;
    }

    el::Configurations c;
    c.setToDefault();
    c.parseFromText("*GLOBAL:\n Filename = default_log.txt");
    c.parseFromText("*GLOBAL:\n Format = %datetime %level %fbase : %msg");
    el::Loggers::reconfigureAllLoggers(c);

    const std::string workspace = argv[1];
    const std::string block_matching_arg = argv[4];
    const std::string evaluator_arg = argv[5];

    int frame_count = 0;
    int block_size = 0;
    int quality_setting = 0;
    int bleed = 0;
    try {
        frame_count = parse_int(argv[2], "frame_count");
        block_size = parse_int(argv[3], "block_size");
        quality_setting = parse_int(argv[6], "quality");
        bleed = parse_int(argv[7], "bleed");
    } catch (const std::exception& ex) {
        std::println(stderr, "{}", ex.what());
        return 1;
    }

    const auto log_path = (std::filesystem::path(workspace) / "dandere2x_cpp.log").generic_string();
    c.parseFromText(std::format("*GLOBAL:\n Filename = {}", log_path));
    el::Loggers::reconfigureAllLoggers(c);

    LOG(INFO) << "Dandere2xCPP 2021 v0.1";
    LOG(INFO) << std::format("evaluator_arg: {}", evaluator_arg);
    LOG(INFO) << std::format("block_matching_arg: {}", block_matching_arg);
    LOG(INFO) << std::format("workspace: {}", workspace);
    LOG(INFO) << std::format("frame_count: {}", frame_count);
    LOG(INFO) << std::format("block_size: {}", block_size);
    LOG(INFO) << std::format("quality setting: {}", quality_setting);

    try {
        auto matcher = get_block_matcher(block_matching_arg);
        auto evaluator = get_evaluator(evaluator_arg);
        driver_difference(workspace, frame_count, block_size, quality_setting, bleed, matcher.get(), evaluator.get());
    } catch (const std::exception& ex) {
        LOG(ERROR) << ex.what();
        std::println(stderr, "{}", ex.what());
        return 1;
    }

    return 0;
}
