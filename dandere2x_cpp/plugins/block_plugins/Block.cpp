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
Purpose:

===================================================================== */

#include "Block.h"

#include <functional>
#include <utility>

namespace {

std::size_t hash_coordinates(int x_start, int y_start, int x_end, int y_end) {
    std::size_t hash = 0;
    const auto mix = [&](int value) {
        hash ^= std::hash<int>{}(value) + 0x9e3779b9 + (hash << 6) + (hash >> 2);
    };
    mix(x_start);
    mix(y_start);
    mix(x_end);
    mix(y_end);
    return hash;
}

}  // namespace

Block::Block(int x_start, int y_start, int x_end, int y_end, double sum)
    : x_start(x_start),
      y_start(y_start),
      x_end(x_end),
      y_end(y_end),
      sum(sum),
      valid(true),
      left_to_right_hash(hash_coordinates(x_start, y_start, x_end, y_end)),
      right_to_left_hash(hash_coordinates(x_end, y_end, x_start, y_start)) {}

void Block::reverse_block() {
    std::swap(x_start, x_end);
    std::swap(y_start, y_end);
    std::swap(left_to_right_hash, right_to_left_hash);
}

//-----------------------------------------------------------------------------
// Purpose: Checks if two blocks are equivalent either by default or under a
//          flip_direction() operation. We can use hashes to efficiently check
//          for this.
//-----------------------------------------------------------------------------
bool Block::is_equivalent(const Block& other) const {
    return (this->left_to_right_hash == other.right_to_left_hash) ||
           (this->left_to_right_hash == other.left_to_right_hash);
}
