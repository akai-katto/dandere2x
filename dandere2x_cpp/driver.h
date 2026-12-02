//
// Created by tyler on 04/04/2021.
//

#ifndef CPP_REWORK_DRIVER_H
#define CPP_REWORK_DRIVER_H

#include <string>

class AbstractBlockMatch;
class AbstractEvaluator;

void driver_difference(const std::string& workspace,
                       int frame_count,
                       int block_size,
                       int quality_setting,
                       int bleed,
                       AbstractBlockMatch* search_library,
                       AbstractEvaluator* evaluation_library);

#endif //CPP_REWORK_DRIVER_H
