//
// Created by tyler on 02/03/2021.
//

#ifndef CPP_REWORK_FRAME_UTILITIES_H
#define CPP_REWORK_FRAME_UTILITIES_H

#include "Frame.h"
#include "../plugins/block_plugins/Block.h"

#include <memory>
#include <vector>

class FrameUtilities{
public:

    static void copy_frame_using_blocks(std::shared_ptr<Frame> final_frame,
                                        std::shared_ptr<Frame> base_image,
                                        const std::vector<std::vector<std::shared_ptr<Block>>>& matched_blocks,
                                        int block_size){
        for (const std::vector<std::shared_ptr<Block>>& row: matched_blocks){

            for (const std::shared_ptr<Block>& block: row) {
                // todo fix this technical debt, see the issues in "Predictive Frame"
                if (block == nullptr)
                    continue;

                if (block->sum == -1) // -1 denotes an invalid block.
                    continue;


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
