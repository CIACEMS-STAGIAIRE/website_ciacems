import { Controller, Get, Post, Body, Patch, Param, Delete, UseGuards } from '@nestjs/common';
import { ProjetsService } from './projets.service';
import { CreateProjetDto } from './dto/create-projet.dto';
import { UpdateProjetDto } from './dto/update-projet.dto';
import { JwtAuthGuard } from '../auth/jwt-auth.guard';

@Controller('projets')
export class ProjetsController {
  constructor(private readonly projetsService: ProjetsService) {}

  @UseGuards(JwtAuthGuard)
  @Post()
  create(@Body() createProjetDto: CreateProjetDto) {
    return this.projetsService.create(createProjetDto);
  }

  @Get()
  findAll() {
    return this.projetsService.findAll();
  }

  @Get(':id')
  findOne(@Param('id') id: string) {
    return this.projetsService.findOne(+id);
  }

  @UseGuards(JwtAuthGuard)
  @Patch(':id')
  update(@Param('id') id: string, @Body() updateProjetDto: UpdateProjetDto) {
    return this.projetsService.update(+id, updateProjetDto);
  }

  @UseGuards(JwtAuthGuard)
  @Delete(':id')
  remove(@Param('id') id: string) {
    return this.projetsService.remove(+id);
  }
}
