//
// Created by tyler on 04/04/2021.
//

#include "driver.h"

#include "dandere2x_utilities.h"
#include "easyloggingpp/easylogging++.h"
#include "frame/Frame.h"
#include "plugins/block_plugins/block_matching/AbstractBlockMatch.h"
#include "plugins/frade_frame/FadeFrame.h"
#include "plugins/predictive_frame/PredictiveFrame.h"

#include <filesystem>
#include <format>
#include <memory>
#include <string>

void driver_difference(const std::string& workspace,
                       const int frame_count,
                       const int block_size,
                       const int quality_setting,
                       const int bleed,
                       AbstractBlockMatch* search_library,
                       AbstractEvaluator* evaluation_library) {

    const std::filesystem::path root{workspace};

    const auto frame_path = [&](int index) {
        return (root / "noised_inputs" / std::format("frame{}.png", index)).string();
    };

    const std::string frame1_path = frame_path(1);
    dandere2x_utilities::wait_for_file(frame1_path);
    auto frame_1 = std::make_shared<Frame>(frame1_path);

    for (int x = 1; x < frame_count; x++) {
        LOG(INFO) << std::format("Current Frame: {}", x);

        const std::string p_data_file = (root / "pframe_data" / std::format("pframe_{}.txt", x)).string();
        const std::string residual_file = (root / "residual_data" / std::format("residual_{}.txt", x)).string();
        const std::string fade_file = (root / "fade_data" / std::format("fade_{}.txt", x)).string();
        const std::string debug_file = (root / "debug" / std::format("debug_{}.png", x)).string();

        const std::string frame_2_path = frame_path(x + 1);
        dandere2x_utilities::wait_for_file(frame_2_path);

        auto frame_2 = std::make_shared<Frame>(frame_2_path);
        auto frame_2_compressed = std::make_shared<Frame>(frame_2_path, quality_setting);

        FadeFrame fade(evaluation_library, frame_1, frame_2, frame_2_compressed, block_size);
        fade.run();
        fade.write(fade_file);

        search_library->set_images(frame_1, frame_2);
        PredictiveFrame predict(evaluation_library, search_library, frame_1, frame_2, frame_2_compressed, block_size,
                                bleed);
        predict.run();
        predict.write(p_data_file, residual_file);

        if (dandere2x_utilities::debug_enabled()) {
            predict.debug_predictive(debug_file);
        }

        frame_1 = frame_2;
    }
}
