//
// Created by tyler on 02/03/2021.
//

#ifndef CPP_REWORK_FRAME_UTILITIES_H
#define CPP_REWORK_FRAME_UTILITIES_H

#include "Frame.h"
#include "../plugins/block_plugins/Block.h"

#include <memory>
#include <optional>
#include <vector>

class FrameUtilities {
public:
    static void copy_frame_using_blocks(std::shared_ptr<Frame> final_frame,
                                        std::shared_ptr<Frame> base_image,
                                        const std::vector<std::vector<std::optional<Block>>>& matched_blocks,
                                        int block_size) {
        for (const std::vector<std::optional<Block>>& row : matched_blocks) {
            for (const std::optional<Block>& block : row) {
                if (!block.has_value()) {
                    continue;
                }

                if (block->sum == -1) { // -1 denotes an invalid block.
                    continue;
                }

                for (int i = 0; i < block_size; i++) {
                    for (int j = 0; j < block_size; j++) {
                        final_frame->set_color(block->x_start + i, block->y_start + j,
                                               base_image->get_color(block->x_end + i, block->y_end + j));
                    }
                }
            }
        }
    }
};

#endif //CPP_REWORK_FRAME_UTILITIES_H
