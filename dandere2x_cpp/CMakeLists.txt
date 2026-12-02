cmake_minimum_required(VERSION 3.28)
project(dandere2x_cpp LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_CXX_SCAN_FOR_MODULES OFF)

add_library(easylogging STATIC easyloggingpp/easylogging++.cc)
target_include_directories(easylogging PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/easyloggingpp)
target_compile_features(easylogging PUBLIC cxx_std_23)

add_executable(dandere2x_cpp
    main.cpp
    driver.cpp
    dandere2x_utilities.cpp
    frame/Frame.cpp
    evaluator/MSE_Function.cpp
    evaluator/SSIM_Function.cpp
    plugins/predictive_frame/PredictiveFrame.cpp
    plugins/frade_frame/FadeFrame.cpp
    plugins/block_plugins/Block.cpp
    plugins/block_plugins/block_matching/DiamondSearch.cpp
    plugins/block_plugins/block_matching/ExhaustiveSearch.cpp
    mingw_print.cpp
)

target_compile_features(dandere2x_cpp PRIVATE cxx_std_23)

find_package(OpenMP)
if(OpenMP_CXX_FOUND)
    target_link_libraries(dandere2x_cpp PRIVATE OpenMP::OpenMP_CXX)
endif()

target_link_libraries(dandere2x_cpp PRIVATE easylogging)

target_compile_options(dandere2x_cpp PRIVATE
    $<$<AND:$<CONFIG:Release>,$<CXX_COMPILER_ID:MSVC>>:/O2>
    $<$<AND:$<CONFIG:Release>,$<NOT:$<CXX_COMPILER_ID:MSVC>>>:-O3>
)
