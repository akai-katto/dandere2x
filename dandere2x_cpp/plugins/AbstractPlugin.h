/*
    This file is part of the Dandere2x project.

    Dandere2x is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    Dandere2x is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with Foobar.  If not, see <https://www.gnu.org/licenses/>.
*/

/*
========= Copyright aka_katto 2018, All rights reserved. ============
Original Author: aka_katto
Date: 4/11/20
Purpose: An abstract class describing inherited d2x_cpp classes.

===================================================================== */


#ifndef CPP_REWORK_ABSTRACTPLUGIN_H
#define CPP_REWORK_ABSTRACTPLUGIN_H

#include <filesystem>
#include <fstream>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "../frame/Frame.h"
#include "block_plugins/Block.h"

class AbstractPlugin {
public:
    virtual ~AbstractPlugin() = default;

    // Note that "current_frame" is not const, and can be updated in the "update_frame" function, once the plugin
    // "updates" it.
    AbstractPlugin(std::shared_ptr<Frame> current_frame,
                   std::shared_ptr<Frame> next_frame,
                   std::shared_ptr<Frame> next_frame_compressed,
                   int block_size) {
        this->current_frame = std::move(current_frame);
        this->next_frame = std::move(next_frame);
        this->next_frame_compressed = std::move(next_frame_compressed);
        this->block_size = block_size;
    }

    // Every plugin needs to be 'ran' to some extent.
    virtual void run() = 0;

    // Every plugin needs to affect the frame somehow after it's done it's processing on it.
    virtual void update_frame() = 0;

    // Writes blocks in a python / c++ safe manner (writes to a tempfile then renames to prevent python from
    // pre-maturely reading). Checks if the "sum" is less than zero for each block, which denotes
    void write_blocks(const std::string& output, const std::vector<std::vector<std::optional<Block>>>& blocks) {
        const auto temp_file = std::filesystem::path(output + ".temp");
        std::ofstream out(temp_file);

        for (const std::vector<std::optional<Block>>& row : blocks) {
            for (const std::optional<Block>& block : row) {
                if (!block.has_value()) {
                    continue;
                }

                if (block->sum != -1) { // -1 denotes an invalid block.
                    out << block->x_start << "\n"
                        << block->y_start << "\n"
                        << block->x_end << "\n"
                        << block->y_end << std::endl;
                }
            }
        }
        out.close();
        std::filesystem::rename(temp_file, output);
    }

    static void write_empty_file(const std::string& output) {
        const auto temp_file = std::filesystem::path(output + ".temp");
        std::ofstream out(temp_file);

        out.close();
        std::filesystem::rename(temp_file, output);
    }

protected:
    // Every plugin *should* utilize some sort of parallel optimization, although it doesn't need t.
    virtual void parallel_function_call(int x, int y) = 0;

    std::shared_ptr<Frame> current_frame;
    std::shared_ptr<Frame> next_frame;
    std::shared_ptr<Frame> next_frame_compressed;

    int block_size;
};

#endif //CPP_REWORK_ABSTRACTPLUGIN_H
