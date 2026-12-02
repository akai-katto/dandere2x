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
Purpose: A data structure representing the movement of a square grid
         within an image and MSE loss between the actual block
         between two frames.
===================================================================== */


#ifndef CPP_REWORK_BLOCK_H
#define CPP_REWORK_BLOCK_H

#include <cstddef>
#include <iostream>
#include <limits>

class Block {

public:
    struct Point {
        int x = 0;
        int y = 0;
    };

    int x_start = -1;
    int y_start = -1;
    int x_end = -1;
    int y_end = -1;
    double sum = std::numeric_limits<double>::infinity();
    bool valid = false;

    Block(int x_start, int y_start, int x_end, int y_end, double sum);

    Block() = default;

    Block(const Block& other) = default;
    Block& operator=(const Block& other) = default;

    [[nodiscard]] bool is_equivalent(const Block& other) const;

    void reverse_block();

    // Compare a blocks mean squared error with relation to another block.
    bool operator<(const Block& other) const {
        return this->sum < other.sum;
    }

    friend std::ostream& operator<<(std::ostream& os, const Block& block) {
        return os << block.x_start << " " << block.y_start << " " << block.x_end << " " << block.y_end << "\n";
    }

// Ignore these sections unless you're working with memoization
protected:
    std::size_t left_to_right_hash = 0;
    std::size_t right_to_left_hash = 0;
};

#endif //CPP_REWORK_BLOCK_H
