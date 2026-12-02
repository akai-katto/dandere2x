//
// Created by Tyler on 4/26/2021.
//

#ifndef CPP_REWORK_FADEFRAME_H
#define CPP_REWORK_FADEFRAME_H

#include <memory>
#include <string>
#include <utility>
#include <vector>

#include "../AbstractPlugin.h"
#include "../../frame/Frame.h"
#include "../block_plugins/Block.h"
#include "../../evaluator/AbstractEvaluator.h"
#include "../block_plugins/block_matching/AbstractBlockMatch.h"

class FadeFrame : public AbstractPlugin {
public:
    FadeFrame(AbstractEvaluator* eval,
              std::shared_ptr<Frame> current_frame,
              std::shared_ptr<Frame> next_frame,
              std::shared_ptr<Frame> next_frame_compressed,
              int block_size) : AbstractPlugin(current_frame,
                                               next_frame,
                                               next_frame_compressed,
                                               block_size) {
        current_frame_copy = current_frame;
        this->eval = eval;
    }

    void run() override;

    void update_frame() override;

    void write(const std::string& fade_file);

private:
    struct FadeBlock {
        int x = 0;
        int y = 0;
        double scalar = 0;
    };

    int get_scalar_for_block(int x, int y);

    void parallel_function_call(int x, int y) override;

    static Frame::Color add_scalar_to_color(Frame::Color other_color, int scalar);

    static void add_scalar_to_image(const std::shared_ptr<Frame>& updated_frame, int x_start, int y_start, int scalar,
                                    int block_size);

    std::shared_ptr<Frame> current_frame_copy;
    AbstractEvaluator* eval = nullptr;
    std::vector<FadeBlock> fade_blocks;
};

#endif //CPP_REWORK_FADEFRAME_H
